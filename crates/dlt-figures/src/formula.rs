//! Figures written in the wiki: a `figure` block in a note gives the axes, the controls and
//! each curve as a formula in the horizontal coordinate `x` and the controls, and this module
//! turns it into a figure like any other, which the site draws and the reader moves and zooms.
//!
//! A block is one `key: value` on each line:
//!
//! ```text
//! id: overlap-above-the-threshold
//! title: Squared overlap with the spike against the signal strength *β*
//! about: The limit of the squared overlap, 1 − 1/β² above β = 1 and 0 below, ...
//! x: signal strength *β* | 0 .. 4
//! y: squared overlap | 0 .. 1
//! control: k | order *k* | 4, 6, 8 | 4
//! control: s | noise *σ* | 0 .. 2 step 0.05 | 1
//! let: b = x / s
//! series: limit | if(b > 1, 1 - 1/b^2, 0)
//! series: threshold | if(b > 1, nan, 0) | grey
//! rule: x = s | the threshold
//! ```
//!
//! A formula has numbers, the names `x`, the controls and the `let`s above it, `pi`, `e`,
//! `nan` and `inf`, the operators `+ - * / ^` and the comparisons `< <= > >=` (1 if true,
//! 0 if not), and the functions `sqrt exp ln log10 abs floor min max tanh sin cos atan erf gamma`,
//! `if(c, a, b)` (`a` where `c` is not zero, `b` where it is), `sum(i, from, to, body)` (the
//! sum of `body` over the whole numbers `i` from `from` to `to`) and `root(t, low, high,
//! body)` (the `t` between `low` and `high` at which `body` is zero, found by bisection).
//! Where a formula is not a number, its curve has a gap.

use std::fmt::Write as _;

use crate::chart::{self, Axis, Chart, Column, Mark, Rule, Scale, Series, number};
use crate::{Build, Control, Figure, Kind};

/// The points at which a curve is computed, and the columns of the readout and the table.
const POINTS: usize = 401;
const COLUMNS: usize = 21;
/// The most terms of a sum, and the steps of the bisection of a root.
const MOST_TERMS: f64 = 100_000.0;
/// The most steps that a `root` takes: Brent's method needs a few dozen at most, and bisection,
/// to which it falls back, halves the bracket down to the precision of a number in fewer.
const ROOT_STEPS: usize = 200;
/// The words that a name may not be.
const FUNCTIONS: [&str; 17] = [
    "sqrt", "exp", "ln", "log10", "abs", "floor", "min", "max", "tanh", "sin", "cos", "atan", "erf", "gamma", "if", "sum", "root",
];
const CONSTANTS: [&str; 4] = ["pi", "e", "nan", "inf"];
const RESERVED: [&str; 9] = ["x", "seed", "width", "height", "part", "x0", "x1", "y0", "y1"];

#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Less,
    AtMost,
    Greater,
    AtLeast,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Function {
    Sqrt,
    Exp,
    Ln,
    Log10,
    Abs,
    Floor,
    Min,
    Max,
    Tanh,
    Sin,
    Cos,
    Atan,
    Erf,
    Gamma,
    If,
}

#[derive(Clone, Debug)]
pub(crate) enum Expr {
    Number(f64),
    /// A value of the environment: `x`, a control, a `let` or the variable of a sum or a root.
    Slot(usize),
    Neg(Box<Expr>),
    Binary(Op, Box<Expr>, Box<Expr>),
    Call(Function, Vec<Expr>),
    /// The slot of the variable, its first and last value, and the body.
    Sum(usize, Box<Expr>, Box<Expr>, Box<Expr>),
    /// The slot of the variable, the ends of the bracket, and the body.
    Root(usize, Box<Expr>, Box<Expr>, Box<Expr>),
    /// A part of the terms of a sum, computed once for a chart: the slot of the sum's variable,
    /// its first value, and the value of the part at each value of the variable.
    Table(usize, f64, Vec<f64>),
}

impl Expr {
    pub(crate) fn eval(&self, env: &mut [f64]) -> f64 {
        match self {
            Expr::Number(value) => *value,
            Expr::Slot(slot) => env[*slot],
            Expr::Neg(inner) => -inner.eval(env),
            Expr::Binary(op, a, b) => {
                let (a, b) = (a.eval(env), b.eval(env));
                let truth = |yes: bool| {
                    if a.is_nan() || b.is_nan() {
                        f64::NAN
                    } else {
                        f64::from(u8::from(yes))
                    }
                };
                match op {
                    Op::Add => a + b,
                    Op::Sub => a - b,
                    Op::Mul => a * b,
                    Op::Div => a / b,
                    Op::Pow => a.powf(b),
                    Op::Less => truth(a < b),
                    Op::AtMost => truth(a <= b),
                    Op::Greater => truth(a > b),
                    Op::AtLeast => truth(a >= b),
                }
            }
            Expr::Call(Function::If, args) => {
                let condition = args[0].eval(env);
                if condition.is_nan() {
                    f64::NAN
                } else if condition != 0.0 {
                    args[1].eval(env)
                } else {
                    args[2].eval(env)
                }
            }
            Expr::Call(function, args) => {
                let first = args[0].eval(env);
                match function {
                    Function::Sqrt => first.sqrt(),
                    Function::Exp => first.exp(),
                    Function::Ln => first.ln(),
                    Function::Log10 => first.log10(),
                    Function::Abs => first.abs(),
                    Function::Floor => first.floor(),
                    Function::Tanh => first.tanh(),
                    Function::Sin => first.sin(),
                    Function::Cos => first.cos(),
                    Function::Atan => first.atan(),
                    Function::Erf => erf(first),
                    Function::Gamma => gamma(first),
                    Function::Min | Function::Max => {
                        let mut best = first;
                        for arg in &args[1..] {
                            let value = arg.eval(env);
                            if value.is_nan() || best.is_nan() {
                                best = f64::NAN;
                            } else if matches!(function, Function::Min) {
                                best = best.min(value);
                            } else {
                                best = best.max(value);
                            }
                        }
                        best
                    }
                    Function::If => unreachable!("handled above"),
                }
            }
            Expr::Sum(slot, from, to, body) => {
                let (from, to) = (from.eval(env).ceil(), to.eval(env).floor());
                if !from.is_finite() || !to.is_finite() || to - from >= MOST_TERMS {
                    return f64::NAN;
                }
                let mut total = 0.0;
                let mut i = from;
                while i <= to {
                    env[*slot] = i;
                    total += body.eval(env);
                    i += 1.0;
                }
                total
            }
            Expr::Table(slot, first, values) => values.get((env[*slot] - first) as usize).copied().unwrap_or(f64::NAN),
            Expr::Root(slot, low, high, body) => {
                let (low, high) = (low.eval(env), high.eval(env));
                brent(low, high, |t| {
                    env[*slot] = t;
                    body.eval(env)
                })
            }
        }
    }
}

impl Expr {
    /// Whether every slot that the expression reads, other than the variables of its own sums
    /// and roots, is one for which `fixed` holds.
    fn only(&self, fixed: &dyn Fn(usize) -> bool) -> bool {
        match self {
            Expr::Number(_) => true,
            Expr::Slot(slot) | Expr::Table(slot, ..) => fixed(*slot),
            Expr::Neg(inner) => inner.only(fixed),
            Expr::Binary(_, a, b) => a.only(fixed) && b.only(fixed),
            Expr::Call(_, args) => args.iter().all(|arg| arg.only(fixed)),
            Expr::Sum(slot, a, b, body) | Expr::Root(slot, a, b, body) => {
                a.only(fixed) && b.only(fixed) && body.only(&|k| k == *slot || fixed(k))
            }
        }
    }

    /// The expression for one chart, in which the slots for which `fixed` holds keep the values
    /// they have in `env`: what reads only those is computed once, and in a sum whose ends are
    /// fixed, what reads only those and the sum's variable is computed once for each term.
    fn specialize(&self, fixed: &dyn Fn(usize) -> bool, env: &mut [f64]) -> Expr {
        if !matches!(self, Expr::Number(_)) && self.only(fixed) {
            return Expr::Number(self.eval(env));
        }
        let mut each = |inner: &Expr| Box::new(inner.specialize(fixed, env));
        match self {
            Expr::Number(_) | Expr::Slot(_) | Expr::Table(..) => self.clone(),
            Expr::Neg(inner) => Expr::Neg(each(inner)),
            Expr::Binary(op, a, b) => Expr::Binary(*op, each(a), each(b)),
            Expr::Call(function, args) => Expr::Call(*function, args.iter().map(|arg| *each(arg)).collect()),
            Expr::Root(slot, low, high, body) => Expr::Root(*slot, each(low), each(high), each(body)),
            Expr::Sum(slot, from, to, body) => {
                let (from, to) = (each(from), each(to));
                let body = match (&*from, &*to) {
                    (Expr::Number(a), Expr::Number(b))
                        if a.ceil().is_finite() && b.floor().is_finite() && b.floor() - a.ceil() < MOST_TERMS =>
                    {
                        body.tabulate(*slot, a.ceil(), b.floor(), fixed, env)
                    }
                    _ => body.specialize(fixed, env),
                };
                Expr::Sum(*slot, from, to, Box::new(body))
            }
        }
    }

    /// The body of a sum over `slot` from `first` to `last`, with each part that reads only
    /// the fixed slots and the variable replaced by its table.
    fn tabulate(&self, slot: usize, first: f64, last: f64, fixed: &dyn Fn(usize) -> bool, env: &mut [f64]) -> Expr {
        let with = |k: usize| k == slot || fixed(k);
        if !matches!(self, Expr::Number(_) | Expr::Slot(_) | Expr::Table(..)) && self.only(&with) {
            if self.only(fixed) {
                return Expr::Number(self.eval(env));
            }
            let saved = env[slot];
            let mut values = Vec::new();
            let mut i = first;
            while i <= last {
                env[slot] = i;
                values.push(self.eval(env));
                i += 1.0;
            }
            env[slot] = saved;
            return Expr::Table(slot, first, values);
        }
        let mut each = |inner: &Expr| Box::new(inner.tabulate(slot, first, last, fixed, env));
        match self {
            Expr::Number(_) | Expr::Slot(_) | Expr::Table(..) => self.clone(),
            Expr::Neg(inner) => Expr::Neg(each(inner)),
            Expr::Binary(op, a, b) => Expr::Binary(*op, each(a), each(b)),
            Expr::Call(function, args) => Expr::Call(*function, args.iter().map(|arg| *each(arg)).collect()),
            // A sum or a root inside the terms has a variable of its own: what it can compute
            // once is what reads only the fixed slots.
            Expr::Sum(..) | Expr::Root(..) => self.specialize(fixed, env),
        }
    }
}

/// The zero of `f` between `a` and `b`, where `f` changes sign, by Brent's method: inverse
/// quadratic interpolation and secant steps while they make progress, bisection where they do
/// not, so the bracket always holds the zero. To the precision of a number, in a dozen or so
/// evaluations where bisection takes a hundred. Not a number if `f` does not change sign or is
/// not a number somewhere on the way.
fn brent(a: f64, b: f64, mut f: impl FnMut(f64) -> f64) -> f64 {
    let (mut a, mut b) = (a, b);
    let (mut fa, mut fb) = (f(a), f(b));
    if !(fa.is_finite() && fb.is_finite()) || fa * fb > 0.0 {
        return f64::NAN;
    }
    if fa == 0.0 {
        return a;
    }
    let (mut c, mut fc) = (b, fb);
    let (mut d, mut e) = (b - a, b - a);
    for _ in 0..ROOT_STEPS {
        if (fb > 0.0) == (fc > 0.0) {
            // The zero lies between `a` and `b`: `c` takes the place of `a`.
            c = a;
            fc = fa;
            d = b - a;
            e = d;
        }
        if fc.abs() < fb.abs() {
            // `b` is the best guess so far.
            a = b;
            b = c;
            c = a;
            fa = fb;
            fb = fc;
            fc = fa;
        }
        let tolerance = 2.0 * f64::EPSILON * b.abs() + f64::MIN_POSITIVE;
        let half = 0.5 * (c - b);
        if half.abs() <= tolerance || fb == 0.0 {
            return b;
        }
        if e.abs() >= tolerance && fa.abs() > fb.abs() {
            let s = fb / fa;
            let (mut p, mut q) = if a == c {
                (2.0 * half * s, 1.0 - s)
            } else {
                let (q, r) = (fa / fc, fb / fc);
                (
                    s * (2.0 * half * q * (q - r) - (b - a) * (r - 1.0)),
                    (q - 1.0) * (r - 1.0) * (s - 1.0),
                )
            };
            if p > 0.0 {
                q = -q;
            }
            p = p.abs();
            if 2.0 * p < (3.0 * half * q - (tolerance * q).abs()).min((e * q).abs()) {
                e = d;
                d = p / q;
            } else {
                d = half;
                e = d;
            }
        } else {
            d = half;
            e = d;
        }
        a = b;
        fa = fb;
        b += if d.abs() > tolerance { d } else { tolerance.copysign(half) };
        fb = f(b);
        if fb.is_nan() {
            return f64::NAN;
        }
    }
    b
}

/// The error function: its Taylor series near zero and the continued fraction of its
/// complement far out, within 1e-12 of the true value.
pub fn erf(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 {
        return x;
    }
    if x < 0.0 {
        return -erf(-x);
    }
    if x > 6.0 {
        return 1.0;
    }
    if x < 2.5 {
        // The Taylor series, which converges fast here.
        let mut term = x;
        let mut total = x;
        let mut k = 0.0;
        loop {
            k += 1.0;
            term *= -x * x / k;
            let next = term / (2.0 * k + 1.0);
            total += next;
            if next.abs() <= 1e-17 * total.abs() || k > 200.0 {
                break;
            }
        }
        return total * 2.0 / std::f64::consts::PI.sqrt();
    }
    // The continued fraction of the complementary function, far out.
    let mut fraction = 0.0;
    for k in (1..=60).rev() {
        fraction = (k as f64 / 2.0) / (x + fraction);
    }
    1.0 - (-x * x).exp() / std::f64::consts::PI.sqrt() / (x + fraction)
}

/// The gamma function, by the approximation of Lanczos with `g = 7` and nine terms, and the
/// reflection formula below one half: within a few parts in 1e15. `gamma(n + 1)` is `n!`.
pub fn gamma(x: f64) -> f64 {
    const G: f64 = 7.0;
    const C: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x.is_nan() {
        return f64::NAN;
    }
    if x < 0.5 {
        return std::f64::consts::PI / ((std::f64::consts::PI * x).sin() * gamma(1.0 - x));
    }
    let x = x - 1.0;
    let t = x + G + 0.5;
    let sum: f64 = C[0] + (1..9).map(|i| C[i] / (x + i as f64)).sum::<f64>();
    (2.0 * std::f64::consts::PI).sqrt() * t.powf(x + 0.5) * (-t).exp() * sum
}

// ---- Reading a formula -------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Name(String),
    Symbol(&'static str),
}

fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            // An exponent, if a digit follows the `e` (after a sign).
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                let mut j = i + 1;
                if j < chars.len() && (chars[j] == '+' || chars[j] == '-') {
                    j += 1;
                }
                if j < chars.len() && chars[j].is_ascii_digit() {
                    i = j;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let word: String = chars[start..i].iter().collect();
            out.push(Token::Number(word.parse().map_err(|_| format!("`{word}` is not a number"))?));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            out.push(Token::Name(chars[start..i].iter().collect()));
        } else {
            let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
            let symbol = match two.as_str() {
                "<=" => Some("<="),
                ">=" => Some(">="),
                _ => None,
            };
            if let Some(symbol) = symbol {
                out.push(Token::Symbol(symbol));
                i += 2;
                continue;
            }
            let symbol = match c {
                '+' => "+",
                '-' | '−' => "-",
                '*' | '·' | '×' => "*",
                '/' => "/",
                '^' => "^",
                '(' => "(",
                ')' => ")",
                ',' => ",",
                '<' => "<",
                '>' => ">",
                _ => return Err(format!("`{c}` cannot stand in a formula")),
            };
            out.push(Token::Symbol(symbol));
            i += 1;
        }
    }
    Ok(out)
}

/// Reads a formula, with the names that it may use, each with its slot. `slots` counts the
/// slots in use, and grows with the variables of sums and roots.
struct Reader<'a> {
    tokens: Vec<Token>,
    at: usize,
    names: Vec<(String, usize)>,
    slots: &'a mut usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn is(&self, symbol: &str) -> bool {
        matches!(self.peek(), Some(Token::Symbol(s)) if *s == symbol)
    }

    fn expect(&mut self, symbol: &str) -> Result<(), String> {
        if self.is(symbol) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("expected `{symbol}` {}", self.where_()))
        }
    }

    fn where_(&self) -> String {
        match self.peek() {
            None => "at the end of the formula".to_string(),
            Some(Token::Number(value)) => format!("before `{value}`"),
            Some(Token::Name(name)) => format!("before `{name}`"),
            Some(Token::Symbol(symbol)) => format!("before `{symbol}`"),
        }
    }

    fn comparison(&mut self) -> Result<Expr, String> {
        let left = self.sum()?;
        let op = match self.peek() {
            Some(Token::Symbol("<")) => Op::Less,
            Some(Token::Symbol("<=")) => Op::AtMost,
            Some(Token::Symbol(">")) => Op::Greater,
            Some(Token::Symbol(">=")) => Op::AtLeast,
            _ => return Ok(left),
        };
        self.at += 1;
        let right = self.sum()?;
        Ok(Expr::Binary(op, Box::new(left), Box::new(right)))
    }

    fn sum(&mut self) -> Result<Expr, String> {
        let mut left = self.product()?;
        loop {
            let op = if self.is("+") {
                Op::Add
            } else if self.is("-") {
                Op::Sub
            } else {
                return Ok(left);
            };
            self.at += 1;
            left = Expr::Binary(op, Box::new(left), Box::new(self.product()?));
        }
    }

    fn product(&mut self) -> Result<Expr, String> {
        let mut left = self.unary()?;
        loop {
            let op = if self.is("*") {
                Op::Mul
            } else if self.is("/") {
                Op::Div
            } else {
                return Ok(left);
            };
            self.at += 1;
            left = Expr::Binary(op, Box::new(left), Box::new(self.unary()?));
        }
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if self.is("-") {
            self.at += 1;
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        if self.is("+") {
            self.at += 1;
            return self.unary();
        }
        self.power()
    }

    /// A power binds tighter than a sign in front of it, and to the right: `-x^2^3` is
    /// `-(x^(2^3))`.
    fn power(&mut self) -> Result<Expr, String> {
        let base = self.atom()?;
        if self.is("^") {
            self.at += 1;
            let exponent = self.unary()?;
            return Ok(Expr::Binary(Op::Pow, Box::new(base), Box::new(exponent)));
        }
        Ok(base)
    }

    fn atom(&mut self) -> Result<Expr, String> {
        match self.peek().cloned() {
            Some(Token::Number(value)) => {
                self.at += 1;
                Ok(Expr::Number(value))
            }
            Some(Token::Symbol("(")) => {
                self.at += 1;
                let inner = self.comparison()?;
                self.expect(")")?;
                Ok(inner)
            }
            Some(Token::Name(name)) => {
                self.at += 1;
                if self.is("(") {
                    return self.call(&name);
                }
                if let Some((_, slot)) = self.names.iter().rev().find(|(known, _)| *known == name) {
                    return Ok(Expr::Slot(*slot));
                }
                match name.as_str() {
                    "pi" => Ok(Expr::Number(std::f64::consts::PI)),
                    "e" => Ok(Expr::Number(std::f64::consts::E)),
                    "nan" => Ok(Expr::Number(f64::NAN)),
                    "inf" => Ok(Expr::Number(f64::INFINITY)),
                    _ => {
                        let known: Vec<&str> = self.names.iter().map(|(name, _)| name.as_str()).collect();
                        Err(format!(
                            "`{name}` is not a name the formula knows; it knows {}, `pi`, `e`, `nan` and `inf`",
                            known.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")
                        ))
                    }
                }
            }
            _ => Err(format!("expected a number, a name or `(` {}", self.where_())),
        }
    }

    fn call(&mut self, name: &str) -> Result<Expr, String> {
        self.expect("(")?;
        if name == "sum" || name == "root" {
            let variable = match self.peek().cloned() {
                Some(Token::Name(variable)) if !FUNCTIONS.contains(&variable.as_str()) && !CONSTANTS.contains(&variable.as_str()) => {
                    variable
                }
                _ => return Err(format!("`{name}` takes the name of its variable first, {}", self.where_())),
            };
            self.at += 1;
            self.expect(",")?;
            let first = self.comparison()?;
            self.expect(",")?;
            let second = self.comparison()?;
            self.expect(",")?;
            let slot = *self.slots;
            *self.slots += 1;
            self.names.push((variable, slot));
            let body = self.comparison();
            self.names.pop();
            let body = body?;
            self.expect(")")?;
            let (first, second, body) = (Box::new(first), Box::new(second), Box::new(body));
            return Ok(if name == "sum" {
                Expr::Sum(slot, first, second, body)
            } else {
                Expr::Root(slot, first, second, body)
            });
        }
        let mut args = vec![self.comparison()?];
        while self.is(",") {
            self.at += 1;
            args.push(self.comparison()?);
        }
        self.expect(")")?;
        let (function, count) = match name {
            "sqrt" => (Function::Sqrt, Some(1)),
            "exp" => (Function::Exp, Some(1)),
            "ln" => (Function::Ln, Some(1)),
            "log10" => (Function::Log10, Some(1)),
            "abs" => (Function::Abs, Some(1)),
            "floor" => (Function::Floor, Some(1)),
            "tanh" => (Function::Tanh, Some(1)),
            "sin" => (Function::Sin, Some(1)),
            "cos" => (Function::Cos, Some(1)),
            "atan" => (Function::Atan, Some(1)),
            "erf" => (Function::Erf, Some(1)),
            "gamma" => (Function::Gamma, Some(1)),
            "if" => (Function::If, Some(3)),
            "min" => (Function::Min, None),
            "max" => (Function::Max, None),
            _ => return Err(format!("there is no function `{name}`; there are {}", FUNCTIONS.join(", "))),
        };
        match count {
            Some(count) if args.len() != count => Err(format!("`{name}` takes {count} argument(s), not {}", args.len())),
            None if args.len() < 2 => Err(format!("`{name}` takes two or more arguments")),
            _ => Ok(Expr::Call(function, args)),
        }
    }
}

/// Reads one formula that may use `names`; the variables of its sums and roots take slots
/// from `slots` on.
pub(crate) fn formula(text: &str, names: &[(String, usize)], slots: &mut usize) -> Result<Expr, String> {
    let mut reader = Reader {
        tokens: tokens(text)?,
        at: 0,
        names: names.to_vec(),
        slots,
    };
    if reader.tokens.is_empty() {
        return Err("the formula is empty".to_string());
    }
    let expr = reader.comparison()?;
    if reader.at < reader.tokens.len() {
        return Err(format!("the formula goes on where it should end, {}", reader.where_()));
    }
    Ok(expr)
}

// ---- Reading a block ---------------------------------------------------------------------

struct Line {
    title: String,
    min: f64,
    max: f64,
    scale: Scale,
}

struct Curve {
    name: String,
    expr: Expr,
    slot: u8,
    mark: Mark,
}

struct Guide {
    vertical: bool,
    at: Expr,
    label: String,
}

/// A figure written as formulas.
pub struct Formula {
    x: Line,
    y: Line,
    /// The `let`s, in their order, each computed into its slot.
    lets: Vec<(usize, Expr)>,
    curves: Vec<Curve>,
    rules: Vec<Guide>,
    /// How many slots a computation needs: `x`, the controls, the `let`s and the variables.
    slots: usize,
    controls: usize,
}

pub(crate) fn range(text: &str) -> Result<(f64, f64), String> {
    let (a, b) = text
        .split_once("..")
        .ok_or_else(|| format!("expected a range `low .. high`, found `{}`", text.trim()))?;
    let number = |text: &str| -> Result<f64, String> {
        text.trim()
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .ok_or_else(|| format!("`{}` is not a number", text.trim()))
    };
    let (low, high) = (number(a)?, number(b)?);
    if low >= high {
        return Err(format!("the range from {low} to {high} is empty"));
    }
    Ok((low, high))
}

fn axis_line(value: &str) -> Result<Line, String> {
    let parts: Vec<&str> = value.split('|').map(str::trim).collect();
    if parts.len() < 2 || parts.len() > 3 || parts[0].is_empty() {
        return Err("an axis is `title | low .. high`, with `| log` after it for a logarithmic scale".to_string());
    }
    let (min, max) = range(parts[1])?;
    let scale = match parts.get(2) {
        None => Scale::Linear,
        Some(&"log") if min > 0.0 => Scale::Log,
        Some(&"log") => return Err("a logarithmic axis starts above zero".to_string()),
        Some(other) => return Err(format!("an axis is linear or `log`, not `{other}`")),
    };
    Ok(Line {
        title: parts[0].to_string(),
        min,
        max,
        scale,
    })
}

pub(crate) fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

pub(crate) fn valid_name(name: &str, taken: &[(String, usize)]) -> Result<(), String> {
    let mut chars = name.chars();
    let well_formed = chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !well_formed {
        return Err(format!(
            "`{name}` is not a name: a name is lower-case letters, digits and `_`, starting with a letter"
        ));
    }
    if FUNCTIONS.contains(&name) || CONSTANTS.contains(&name) || RESERVED.contains(&name) {
        return Err(format!(
            "`{name}` is taken: it names a function, a constant or a setting of every figure"
        ));
    }
    if taken.iter().any(|(known, _)| known == name) {
        return Err(format!("`{name}` is given twice"));
    }
    Ok(())
}

/// What a block defines: the figure, with the line of the block (from 0) where something is
/// wrong if it is.
fn read(spec: &str, file: &str) -> Result<Figure, (usize, String)> {
    // A block with a frame draws shapes, and not curves against axes.
    if spec
        .lines()
        .any(|line| line.split_once(':').is_some_and(|(key, _)| key.trim() == "frame"))
    {
        return crate::diagram::read(spec, file);
    }
    let (mut id, mut title, mut about) = (None, None, None);
    let (mut x, mut y) = (None, None);
    let mut controls: Vec<Control> = Vec::new();
    // The names in their slots: `x` first, then the controls, then the `let`s. The formulas
    // are read once every control is known, so that a control may come after a formula.
    let mut lets: Vec<(usize, String, String)> = Vec::new();
    let mut curves: Vec<(usize, String, String, Vec<String>)> = Vec::new();
    let mut rules: Vec<(usize, bool, String, String)> = Vec::new();
    let mut taken: Vec<(String, usize)> = Vec::new();
    for (k, line) in spec.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let fail = |message: String| (k, message);
        let (key, value) = line
            .split_once(':')
            .map(|(key, value)| (key.trim(), value.trim()))
            .ok_or_else(|| fail(format!("expected `key: value`, found `{}`", line.trim())))?;
        match key {
            "id" => {
                let good = !value.is_empty() && value.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                if !good {
                    return Err(fail("an `id` is lower-case-with-hyphens".to_string()));
                }
                id = Some(value.to_string());
            }
            "title" => title = Some(value.to_string()),
            "about" => about = Some(value.to_string()),
            "x" => x = Some(axis_line(value).map_err(fail)?),
            "y" => y = Some(axis_line(value).map_err(fail)?),
            "control" => {
                let parts: Vec<&str> = value.split('|').map(str::trim).collect();
                if parts.len() != 4 {
                    return Err(fail(
                        "a control is `name | label | low .. high step size | default` or `name | label | a, b, c | default`".to_string(),
                    ));
                }
                valid_name(parts[0], &taken).map_err(fail)?;
                let default: f64 = parts[3]
                    .parse()
                    .map_err(|_| fail(format!("the default `{}` is not a number", parts[3])))?;
                let (kind, position) = if parts[2].contains("..") {
                    let (span, step) = parts[2]
                        .split_once("step")
                        .ok_or_else(|| fail("a range of a control ends with `step` and its size".to_string()))?;
                    let (min, max) = range(span).map_err(fail)?;
                    let step: f64 = step
                        .trim()
                        .parse()
                        .ok()
                        .filter(|step: &f64| *step > 0.0 && *step <= max - min)
                        .ok_or_else(|| fail(format!("the step `{}` is not a positive number within the range", step.trim())))?;
                    if !(min..=max).contains(&default) {
                        return Err(fail(format!("the default {default} is outside the range")));
                    }
                    (Kind::Range { min, max, step }, default)
                } else {
                    let mut steps: Vec<(&'static str, f64)> = Vec::new();
                    for entry in parts[2].split(',').map(str::trim) {
                        let value: f64 = entry
                            .parse()
                            .ok()
                            .filter(|value: &f64| value.is_finite())
                            .ok_or_else(|| fail(format!("the step `{entry}` is not a number")))?;
                        steps.push((leak(entry.to_string()), value));
                    }
                    if steps.len() < 2 {
                        return Err(fail("a control with steps has two or more".to_string()));
                    }
                    let position = steps
                        .iter()
                        .position(|(_, value)| *value == default)
                        .ok_or_else(|| fail(format!("the default {default} is not one of the steps")))?;
                    (Kind::Steps(Box::leak(steps.into_boxed_slice())), position as f64)
                };
                taken.push((parts[0].to_string(), 1 + controls.len()));
                controls.push(Control {
                    name: leak(parts[0].to_string()),
                    label: leak(parts[1].to_string()),
                    kind,
                    default: position,
                });
            }
            "let" => {
                let (name, text) = value
                    .split_once('=')
                    .ok_or_else(|| fail("a `let` is `name = formula`".to_string()))?;
                lets.push((k, name.trim().to_string(), text.trim().to_string()));
            }
            "series" => {
                let parts: Vec<&str> = value.split('|').map(str::trim).collect();
                if parts.len() < 2 || parts[0].is_empty() {
                    return Err(fail(
                        "a series is `name | formula`, with `| grey` or `| dots` after it if wanted".to_string(),
                    ));
                }
                curves.push((
                    k,
                    parts[0].to_string(),
                    parts[1].to_string(),
                    parts[2..].iter().map(|s| s.to_string()).collect(),
                ));
            }
            "rule" => {
                let (at, label) = value.split_once('|').unwrap_or((value, ""));
                let (axis, text) = at
                    .split_once('=')
                    .ok_or_else(|| fail("a rule is `x = formula | label` or `y = formula | label`".to_string()))?;
                let vertical = match axis.trim() {
                    "x" => true,
                    "y" => false,
                    other => return Err(fail(format!("a rule stands at `x` or at `y`, not at `{other}`"))),
                };
                rules.push((k, vertical, text.trim().to_string(), label.trim().to_string()));
            }
            other => {
                return Err(fail(format!(
                    "a figure block has no `{other}`; its keys are id, title, about, x, y, control, let, series and rule, and a diagram's are frame and its shapes"
                )));
            }
        }
    }
    let last = spec.lines().count().saturating_sub(1);
    let missing = |what: &str| (0, format!("a figure block needs a `{what}:` line"));
    let id = id.ok_or_else(|| missing("id"))?;
    let title = title.filter(|t| !t.is_empty()).ok_or_else(|| missing("title"))?;
    let about = about.ok_or_else(|| missing("about"))?;
    if about.chars().count() < 120 {
        return Err((
            0,
            "`about` says how the figure is computed, in enough detail to repeat it: from which statement each formula comes and over what range, in at least 120 characters".to_string(),
        ));
    }
    let x = x.ok_or_else(|| missing("x"))?;
    let y = y.ok_or_else(|| missing("y"))?;
    if curves.is_empty() {
        return Err(missing("series"));
    }

    let mut names: Vec<(String, usize)> = vec![("x".to_string(), 0)];
    names.extend(taken.iter().cloned());
    let mut slots = 1 + controls.len();
    let mut read_lets = Vec::new();
    for (k, name, text) in lets {
        valid_name(&name, &names[1..]).map_err(|message| (k, message))?;
        let slot = slots;
        slots += 1;
        let expr = formula(&text, &names, &mut slots).map_err(|message| (k, message))?;
        names.push((name, slot));
        read_lets.push((slot, expr));
    }
    let mut hues = 0u8;
    let mut read_curves = Vec::new();
    for (k, name, text, options) in curves {
        let expr = formula(&text, &names, &mut slots).map_err(|message| (k, message))?;
        let (mut grey, mut mark) = (false, Mark::Line);
        for option in options {
            match option.as_str() {
                "grey" => grey = true,
                "dots" => mark = Mark::Dots,
                other => return Err((k, format!("a series may be `grey` or `dots`, not `{other}`"))),
            }
        }
        let slot = if grey {
            0
        } else {
            hues += 1;
            if hues > 3 {
                return Err((
                    k,
                    "a figure has at most three coloured series; show the others in `grey`".to_string(),
                ));
            }
            hues
        };
        read_curves.push(Curve { name, expr, slot, mark });
    }
    let mut read_rules = Vec::new();
    for (k, vertical, text, label) in rules {
        let at = formula(&text, &names, &mut slots).map_err(|message| (k, message))?;
        read_rules.push(Guide { vertical, at, label });
    }
    let formula = Formula {
        x,
        y,
        lets: read_lets,
        curves: read_curves,
        rules: read_rules,
        slots,
        controls: controls.len(),
    };
    let figure = Figure {
        id: leak(id),
        title: leak(title),
        about: leak(about),
        file: leak(file.to_string()),
        controls: Box::leak(controls.into_boxed_slice()),
        sampled: false,
        build: Build::Formula(Box::leak(Box::new(formula))),
    };
    // At its defaults the figure has to show something.
    let chart = figure.chart(&figure.defaults()).expect("a figure of formulas has data");
    // A series of dots has no curve: its values are at the columns of the table.
    let empty = |series: &crate::chart::Series| {
        series.curve.iter().all(|(_, y)| !y.is_finite()) && series.values.iter().flatten().all(|y| !y.is_finite())
    };
    if chart.series.iter().all(empty) {
        return Err((
            last,
            "at the defaults of the controls no series has a value anywhere on the axis".to_string(),
        ));
    }
    Ok(figure)
}

impl Formula {
    /// The values of the environment at `x`, for the values of the controls.
    fn at(&self, x: f64, values: &[f64], env: &mut [f64]) {
        env[0] = x;
        env[1..=self.controls].copy_from_slice(&values[..self.controls]);
        for (slot, expr) in &self.lets {
            env[*slot] = expr.eval(env);
        }
    }

    /// The formulas for the values of the controls: the environment with the controls and the
    /// `let`s that do not depend on `x` set, the other `let`s, and the curves, each with what
    /// does not change along the axis computed once.
    fn prepare(&self, values: &[f64]) -> (Vec<f64>, Vec<(usize, Expr)>, Vec<Expr>) {
        let mut env = vec![f64::NAN; self.slots];
        env[1..=self.controls].copy_from_slice(&values[..self.controls]);
        let mut fixed = vec![false; self.slots];
        fixed[1..=self.controls].iter_mut().for_each(|slot| *slot = true);
        let mut lets = Vec::new();
        for (slot, expr) in &self.lets {
            let known = fixed.clone();
            let is_fixed = |k: usize| known[k];
            if expr.only(&is_fixed) {
                env[*slot] = expr.eval(&mut env);
                fixed[*slot] = true;
            } else {
                lets.push((*slot, expr.specialize(&is_fixed, &mut env)));
            }
        }
        let is_fixed = |k: usize| fixed[k];
        let curves = self.curves.iter().map(|curve| curve.expr.specialize(&is_fixed, &mut env)).collect();
        (env, lets, curves)
    }

    /// `count` points along an axis, evenly in its own scale.
    fn along(line: &Line, count: usize) -> Vec<f64> {
        (0..count)
            .map(|k| {
                let t = k as f64 / (count - 1) as f64;
                match line.scale {
                    Scale::Linear => line.min + t * (line.max - line.min),
                    Scale::Log => line.min * (line.max / line.min).powf(t),
                }
            })
            .collect()
    }

    pub(crate) fn chart(&self, title: &str, values: &[f64]) -> Chart {
        let (mut env, lets, exprs) = self.prepare(values);
        let points = Formula::along(&self.x, POINTS);
        let columns = Formula::along(&self.x, COLUMNS);
        // Every curve at each point, with the `let`s that change along the axis computed once
        // for all of them.
        let mut read = |xs: &[f64]| -> Vec<Vec<Option<f64>>> {
            let mut out = vec![Vec::with_capacity(xs.len()); exprs.len()];
            for &x in xs {
                env[0] = x;
                for (slot, expr) in &lets {
                    env[*slot] = expr.eval(&mut env);
                }
                for (k, expr) in exprs.iter().enumerate() {
                    let y = expr.eval(&mut env);
                    out[k].push(y.is_finite().then_some(y));
                }
            }
            out
        };
        let along = read(&points);
        let at_columns = read(&columns);
        let series = self
            .curves
            .iter()
            .enumerate()
            .map(|(k, curve)| Series {
                name: curve.name.clone(),
                slot: curve.slot,
                mark: curve.mark,
                curve: if curve.mark == Mark::Line {
                    points
                        .iter()
                        .zip(&along[k])
                        .map(|(&x, y)| y.map_or((f64::NAN, f64::NAN), |y| (x, y)))
                        .collect()
                } else {
                    Vec::new()
                },
                base: Vec::new(),
                values: at_columns[k].clone(),
                label: None,
            })
            .collect::<Vec<_>>();
        let mut env = vec![f64::NAN; self.slots];
        let rules = self
            .rules
            .iter()
            .filter_map(|rule| {
                self.at(f64::NAN, values, &mut env);
                let at = rule.at.eval(&mut env);
                at.is_finite().then(|| Rule {
                    at,
                    vertical: rule.vertical,
                    label: rule.label.clone(),
                })
            })
            .collect();
        let axis = |line: &Line| Axis {
            title: line.title.clone(),
            min: line.min,
            max: line.max,
            scale: line.scale,
            ticks: chart::ticks(line.scale, line.min, line.max, 7),
        };
        let mut alt = format!("{}: ", chart::marked(title, "", ""));
        for (k, curve) in self.curves.iter().enumerate() {
            let _ = write!(alt, "{}{}", if k > 0 { ", " } else { "" }, chart::marked(&curve.name, "", ""));
        }
        let _ = write!(alt, ", against {}.", chart::marked(&self.x.title, "", ""));
        Chart {
            x: axis(&self.x),
            y: axis(&self.y),
            lead: vec![self.x.title.clone()],
            columns: columns.iter().map(|&x| Column { x, cells: vec![number(x)] }).collect(),
            series,
            rules,
            alt,
        }
    }
}

thread_local! {
    /// The figures that blocks have defined on this thread, each with its block: the site and
    /// the checks read a vault on one thread, and the page in the browser has one.
    static DEFINED: std::cell::RefCell<Vec<(&'static Figure, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The figures that blocks have defined.
pub fn defined() -> Vec<&'static Figure> {
    DEFINED.with(|defined| defined.borrow().iter().map(|(figure, _)| *figure).collect())
}

/// The figures that blocks have defined on one thread, for a thread that works beside it.
#[derive(Clone)]
pub struct Defined(Vec<(&'static Figure, String)>);

/// The figures that blocks have defined on this thread, to hand to another one.
pub fn share() -> Defined {
    DEFINED.with(|defined| Defined(defined.borrow().clone()))
}

/// Makes the figures of another thread the figures of this one: a thread that takes over a
/// part of the work on a vault finds the figures that the vault's notes define.
pub fn adopt(shared: &Defined) {
    DEFINED.with(|defined| defined.borrow_mut().clone_from(&shared.0));
}

/// Forgets every figure that a block defined, before a vault is read again.
pub fn forget() {
    DEFINED.with(|defined| defined.borrow_mut().clear());
}

/// Defines the figure of a block that `file` holds. A figure that the same file defined before
/// is replaced. What is wrong comes with the line of the block, from 0.
pub fn define(spec: &str, file: &str) -> Result<&'static Figure, (usize, String)> {
    let figure = read(spec, file)?;
    if crate::built_in(figure.id).is_some() {
        return Err((
            0,
            format!(
                "the figure `{}` is a module of the crate `dlt-figures`; choose another id",
                figure.id
            ),
        ));
    }
    DEFINED.with(|defined| {
        let mut defined = defined.borrow_mut();
        if let Some(i) = defined.iter().position(|(other, _)| other.id == figure.id) {
            if defined[i].0.file != figure.file {
                return Err((0, format!("the figure `{}` is defined in {} too", figure.id, defined[i].0.file)));
            }
            defined.remove(i);
        }
        let figure: &'static Figure = Box::leak(Box::new(figure));
        defined.push((figure, spec.to_string()));
        Ok(figure)
    })
}

/// The series of a figure that are out of sight when the figure opens: at the defaults of the
/// controls they have no value within the axes anywhere. With each, the line of the block that
/// writes it, from 0, and its name. A figure opens on its defaults, and they are the picture
/// that pages show of it, so a curve that is not in it is nearly always a mistake: in its
/// formula, in a default or in the range of an axis. Nothing for a diagram.
pub fn out_of_sight(spec: &str, figure: &Figure) -> Vec<(usize, String)> {
    if !matches!(figure.build, Build::Formula(_)) {
        return Vec::new();
    }
    let Some(chart) = figure.chart(&figure.defaults()) else {
        return Vec::new();
    };
    // A value that rounding puts a hair outside an end of the axis is on the axis.
    let slack = 1e-9 * (chart.y.max - chart.y.min).abs();
    let within = |y: f64| y.is_finite() && y >= chart.y.min - slack && y <= chart.y.max + slack;
    let lines = spec
        .lines()
        .enumerate()
        .filter(|(_, line)| line.split_once(':').is_some_and(|(key, _)| key.trim() == "series"))
        .map(|(k, _)| k);
    chart
        .series
        .iter()
        .zip(lines)
        .filter(|(series, _)| !series.curve.iter().any(|&(_, y)| within(y)) && !series.values.iter().flatten().any(|&y| within(y)))
        .map(|(series, k)| (k, series.name.clone()))
        .collect()
}

/// The block that defines a figure, for the page that hands it to the browser.
pub fn spec_of(id: &str) -> Option<String> {
    DEFINED.with(|defined| {
        defined
            .borrow()
            .iter()
            .find(|(figure, _)| figure.id == id)
            .map(|(_, spec)| spec.clone())
    })
}

/// Answers the page that defines a figure before it asks for it: the block, and the answer is
/// the name of the figure.
pub fn respond(request: &str) -> Result<String, String> {
    define(request, "")
        .map(|figure| figure.id.to_string())
        .map_err(|(line, message)| format!("line {} of the block: {message}", line + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(text: &str) -> f64 {
        let names = vec![("x".to_string(), 0), ("a".to_string(), 1)];
        let mut slots = 2;
        let expr = formula(text, &names, &mut slots).unwrap();
        let mut env = vec![0.0; slots];
        env[0] = 2.0;
        env[1] = 3.0;
        expr.eval(&mut env)
    }

    #[test]
    fn formulas_are_read_as_a_reader_reads_them() {
        assert_eq!(value("1 + 2 * 3"), 7.0);
        assert_eq!(value("(1 + 2) * 3"), 9.0);
        assert_eq!(value("-x^2"), -4.0);
        assert_eq!(value("2^3^2"), 512.0);
        assert_eq!(value("x / a / 2"), 2.0 / 3.0 / 2.0);
        assert_eq!(value("1e-3 * 1E3"), 1.0);
        assert_eq!(value("a − x · 2"), -1.0);
        assert_eq!(value("x < a"), 1.0);
        assert_eq!(value("x >= a"), 0.0);
        assert_eq!(value("if(x > 1, 1 - 1/x^2, 0)"), 0.75);
        assert_eq!(value("max(1, x, a) + min(x, a)"), 5.0);
        assert!(value("if(nan, 1, 2)").is_nan());
        assert!(value("sqrt(-1)").is_nan());
        assert!((value("e^ln(a) + sin(pi/2)") - 4.0).abs() < 1e-12);
        assert!((value("log10(1000)") - 3.0).abs() < 1e-12);
    }

    #[test]
    fn a_chart_computes_what_its_formulas_say_at_every_point() {
        // Parts of sums that the chart computes once, a sum whose ends move along the axis,
        // a sum inside a sum, a root over a sum, and `let`s of both kinds: every value of the
        // chart has to be what the formulas give when they are computed afresh at its point.
        let spec = "id: prepared-equals-direct\ntitle: Test\nabout: A figure whose formulas mix parts that change along the axis with parts that do not, to compare what the chart computes with the formulas computed afresh at each point.\nx: n | 1 .. 100 | log\ny: y | 0 .. 10\ncontrol: a | a | 1.1 .. 3 step 0.1 | 1.5\ncontrol: c | c | 1, 2, 3 | 2\nlet: w = c * gamma(a + 1)\nlet: t = root(k, 0.000000001, 1000, k - 0.01 - sum(i, 1, 60, k * i^(-a) / (k + x * i^(-a))))\nseries: one | sum(i, 1, 60, i^(-a) * t^2 / (t + x * i^(-a))^2) * w\nseries: two | sum(i, 1, floor(x), sum(j, 1, 5, j^(-a) / (i + j * c))) + if(x > 10, 1, 0)\nseries: three | t * x | grey\n";
        let figure = read(spec, "test").unwrap();
        let Build::Formula(formula) = &figure.build else { unreachable!() };
        fn tables(expr: &Expr) -> usize {
            match expr {
                Expr::Table(..) => 1,
                Expr::Number(_) | Expr::Slot(_) => 0,
                Expr::Neg(inner) => tables(inner),
                Expr::Binary(_, a, b) => tables(a) + tables(b),
                Expr::Call(_, args) => args.iter().map(tables).sum(),
                Expr::Sum(_, a, b, body) | Expr::Root(_, a, b, body) => tables(a) + tables(b) + tables(body),
            }
        }
        let (_, lets, curves) = formula.prepare(&[1.5, 2.0]);
        // `w` is computed once; in the root and in the first curve, the powers of `i` are tables;
        // the sum whose end moves with `x` keeps its terms.
        assert_eq!(lets.len(), 1);
        assert!(tables(&lets[0].1) >= 1 && tables(&curves[0]) >= 1, "nothing was tabulated");
        // The inner sum over j has fixed ends: its powers of j and its j c are tables, and what
        // reads the outer i is not.
        assert_eq!(tables(&curves[1]), 2);
        for values in [[1.5, 2.0], [2.7, 3.0]] {
            let chart = formula.chart("Test", &values);
            let mut env = vec![f64::NAN; formula.slots];
            let columns = Formula::along(&formula.x, COLUMNS);
            for (k, curve) in formula.curves.iter().enumerate() {
                for (column, &x) in columns.iter().enumerate() {
                    formula.at(x, &values, &mut env);
                    let direct = curve.expr.eval(&mut env);
                    let shown = chart.series[k].values[column].unwrap();
                    assert!(
                        (shown - direct).abs() <= 1e-12 * direct.abs().max(1.0),
                        "{k} at {x}: {shown} {direct}"
                    );
                }
            }
        }
    }

    #[test]
    fn sums_and_roots_have_variables_of_their_own() {
        assert_eq!(value("sum(i, 1, 100, i)"), 5050.0);
        assert!((value("sum(i, 1, 100000, 1/i^2)") - std::f64::consts::PI.powi(2) / 6.0).abs() < 1e-4);
        // The variable shadows `x` inside the body only.
        assert_eq!(value("sum(x, 1, 3, x) + x"), 8.0);
        assert!((value("root(t, 0, 2, t^2 - a)") - 3f64.sqrt()).abs() < 1e-12);
        assert!(value("root(t, 2, 3, t^2 - 1)").is_nan());
        assert!(value("sum(i, 1, 1e9, i)").is_nan());
        // A root whose body has a sum in it: the zero of Σ_{i ≤ 10} 1/(i + t) − 1.
        let t = value("root(t, 0, 10, sum(i, 1, 10, 1/(i + t)) - 1)");
        let check: f64 = (1..=10).map(|i| 1.0 / (i as f64 + t)).sum();
        assert!((check - 1.0).abs() < 1e-12, "{t} {check}");
    }

    #[test]
    fn a_wrong_formula_says_what_is_wrong() {
        let names = vec![("x".to_string(), 0)];
        let wrong = |text: &str| formula(text, &names, &mut 1).unwrap_err();
        assert!(wrong("y + 1").contains("`y` is not a name"));
        assert!(wrong("1 +").contains("expected a number"));
        assert!(wrong("(1 + 2").contains("expected `)`"));
        assert!(wrong("1 2").contains("goes on"));
        assert!(wrong("foo(1)").contains("there is no function `foo`"));
        assert!(wrong("if(1, 2)").contains("takes 3"));
        assert!(wrong("sum(1, 2, 3, 4)").contains("variable first"));
        assert!(wrong("2 % 3").contains("`%` cannot stand"));
    }

    #[test]
    fn the_gamma_function_gives_factorials() {
        let mut factorial = 1.0;
        for n in 1..=20 {
            factorial *= n as f64;
            assert!((gamma(n as f64 + 1.0) / factorial - 1.0).abs() < 1e-13, "{n}");
        }
        assert!((gamma(0.5) - std::f64::consts::PI.sqrt()).abs() < 1e-14);
        assert!((gamma(-0.5) + 2.0 * std::f64::consts::PI.sqrt()).abs() < 1e-13);
        assert!(gamma(0.0).is_infinite() || gamma(0.0).is_nan());
        assert!((value("gamma(4) / gamma(2)") - 6.0).abs() < 1e-12);
    }

    #[test]
    fn the_error_function_is_right() {
        // Values from tables of the error function.
        for (x, expected) in [
            (0.0, 0.0),
            (0.1, 0.112_462_916_018_284_9),
            (0.5, 0.520_499_877_813_046_5),
            (1.0, 0.842_700_792_949_714_9),
            (2.0, 0.995_322_265_018_952_7),
            (2.5, 0.999_593_047_982_555),
            (3.0, 0.999_977_909_503_001_4),
            (4.0, 0.999_999_984_582_742_1),
        ] {
            assert!((erf(x) - expected).abs() < 1e-12, "{x}: {} {expected}", erf(x));
            assert!((erf(-x) + expected).abs() < 1e-12);
        }
    }

    const SPEC: &str = "id: test-overlap
title: Squared overlap with the spike against *β*
about: The limit of the squared overlap of the top eigenvector with the spike: one minus one over the square of the signal strength over the noise above the threshold, and zero below it.
x: signal strength *β* | 0 .. 4
y: squared overlap | 0 .. 1
control: s | noise *σ* | 0.5 .. 2 step 0.1 | 1
control: k | order *k* | 4, 6, 8 | 6
let: b = x / s
series: limit | if(b > 1, 1 - 1/b^2, 0)
series: order | k / 10 | grey
rule: x = s | the threshold
";

    #[test]
    fn a_block_makes_a_figure() {
        forget();
        let figure = define(SPEC, "wiki/results/A.md").unwrap();
        assert_eq!(figure.id, "test-overlap");
        assert_eq!(figure.kind(), "Interactive figure");
        assert_eq!(crate::find("test-overlap").map(|f| f.file), Some("wiki/results/A.md"));
        assert!(spec_of("test-overlap").unwrap().contains("rule: x = s"));
        let controls = figure.controls_html();
        assert!(
            controls.contains("name=\"s\"") && controls.contains("value=\"1\" checked"),
            "{controls}"
        );
        // The defaults: s = 1 and k = 6, the second step.
        let chart = figure.chart(&figure.defaults()).unwrap();
        let limit = &chart.series[0];
        let at = |x: f64| limit.curve.iter().find(|(px, _)| (px - x).abs() < 1e-9).unwrap().1;
        assert!((at(2.0) - 0.75).abs() < 1e-12 && at(0.5) == 0.0);
        assert!(chart.series[1].values.iter().all(|v| *v == Some(0.6)));
        assert_eq!(chart.series[1].slot, 0);
        assert_eq!(chart.rules.len(), 1);
        assert_eq!(chart.rules[0].at, 1.0);
        assert_eq!(chart.columns.len(), COLUMNS);
        // A control moved: the threshold moves with the noise.
        let moved = figure.args(&[("s", "2")]).unwrap();
        let chart = figure.chart(&moved).unwrap();
        assert_eq!(chart.rules[0].at, 2.0);
        // Through the requests of the page.
        let body = crate::respond("test-overlap\ns=1.5\nk=2").unwrap();
        assert!(body.contains("<svg") && !body.contains("NaN"));
        // The same file defines it again; another file may not.
        assert!(define(SPEC, "wiki/results/A.md").is_ok());
        assert!(
            define(SPEC, "wiki/results/B.md")
                .err()
                .unwrap()
                .1
                .contains("defined in wiki/results/A.md")
        );
        forget();
        assert!(crate::find("test-overlap").is_none());
    }

    #[test]
    fn a_wrong_block_says_where() {
        let wrong = |spec: &str| read(spec, "f.md").err().unwrap();
        let base = SPEC.replace("id: test-overlap", "id: test-wrong");
        assert_eq!(wrong(&base.replace("let: b = x / s", "let: b = x / q")).0, 7);
        assert!(wrong(&base.replace("| 0 .. 4", "| 4 .. 0")).1.contains("empty"));
        assert!(
            wrong(&base.replace("| 4, 6, 8 | 6", "| 4, 6, 8 | 5"))
                .1
                .contains("not one of the steps")
        );
        assert!(wrong(&base.replace("control: s |", "control: sqrt |")).1.contains("taken"));
        assert!(wrong(&base.replace("control: k | order", "control: s | order")).1.contains("twice"));
        assert!(
            wrong(&base.replace("series: limit", "color: red\nseries: limit"))
                .1
                .contains("no `color`")
        );
        let short: String = base
            .lines()
            .map(|line| if line.starts_with("about:") { "about: Too short." } else { line })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(wrong(&short).1.contains("120"));
        assert!(
            wrong(&base.replace("1 - 1/b^2, 0)", "nan, nan)").replace("k / 10", "nan"))
                .1
                .contains("no series has a value")
        );
        // A figure of dots alone shows something: dots have their values at the columns and
        // no curve.
        let dots = base
            .replace("series: limit | if(b > 1, 1 - 1/b^2, 0)\n", "")
            .replace("k / 10 | grey", "k / 10 | dots");
        assert!(read(&dots, "f.md").is_ok());
        assert!(wrong(&dots.replace("k / 10", "nan")).1.contains("no series has a value"));
        assert!(
            wrong(&format!("{base}series: a | 1\nseries: b | 2\nseries: c | 3\n"))
                .1
                .contains("at most three")
        );
        assert!(read(&base.replace("id: test-wrong", "id: least-squares-risk"), "f.md").is_ok());
    }

    #[test]
    fn a_series_that_shows_nothing_at_the_defaults_is_found() {
        let sight = |spec: &str| {
            let figure = read(spec, "f.md").unwrap();
            out_of_sight(spec, &figure)
        };
        let base = SPEC.replace("id: test-overlap", "id: test-sight");
        // Every series of the example is in the picture.
        assert!(sight(&base).is_empty());
        // A control that holds a logarithm, used as the number itself: the logarithm of a
        // negative number is not a number, and the curve is empty beside one that is drawn.
        let log = base
            .replace(
                "control: k | order *k* | 4, 6, 8 | 6",
                "control: k | confidence (log10) | -4, -3, -2 | -3",
            )
            .replace("series: order | k / 10 | grey", "series: order | ln(1 / k) / 10 | grey");
        assert_eq!(sight(&log), vec![(9, "order".to_string())]);
        assert!(sight(&log.replace("ln(1 / k)", "ln(1 / 10^k)")).is_empty());
        // A curve that lies above the axis everywhere is not in the picture either.
        assert_eq!(sight(&base.replace("k / 10 | grey", "k | grey")), vec![(9, "order".to_string())]);
        // Dots have their values at the columns and no curve.
        assert!(sight(&base.replace("k / 10 | grey", "k / 10 | dots")).is_empty());
    }
}
