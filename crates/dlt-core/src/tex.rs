//! Reads the symbols out of a LaTeX formula.
//!
//! A symbol is what a reader would call a letter: `x`, `\gamma`, `\mathbb{R}`, `\hat{\beta}`,
//! `\operatorname{tr}`, and names with a fixed label such as `\psi_1`. Everything else in a
//! formula (operators, relations, delimiters, layout, text) is structure and is skipped. The
//! scanner does not judge whether a formula is valid; KaTeX does that.

use std::ops::Range;

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    /// `\name`, or a backslash followed by one other character.
    Cmd(String),
    Char(char),
    Open,
    Close,
    Sub,
    Sup,
}

#[derive(Clone, Debug)]
struct Token {
    tok: Tok,
    span: Range<usize>,
}

fn lex(tex: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut chars = tex.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        let tok = match c {
            '\\' => {
                let mut name = String::new();
                while let Some(&(_, next)) = chars.peek() {
                    if next.is_ascii_alphabetic() {
                        name.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if name.is_empty() {
                    if let Some((_, next)) = chars.next() {
                        name.push(next);
                    }
                } else if name == "operatorname" && matches!(chars.peek(), Some((_, '*'))) {
                    chars.next();
                }
                Tok::Cmd(name)
            }
            '{' => Tok::Open,
            '}' => Tok::Close,
            '_' => Tok::Sub,
            '^' => Tok::Sup,
            c if c.is_whitespace() => continue,
            c => Tok::Char(c),
        };
        let end = chars.peek().map(|&(at, _)| at).unwrap_or(tex.len());
        out.push(Token { tok, span: start..end });
    }
    out
}

/// Commands that print a letter.
const LETTERS: [&str; 44] = [
    "alpha",
    "beta",
    "gamma",
    "delta",
    "epsilon",
    "varepsilon",
    "zeta",
    "eta",
    "theta",
    "vartheta",
    "iota",
    "kappa",
    "lambda",
    "mu",
    "nu",
    "xi",
    "pi",
    "varpi",
    "rho",
    "varrho",
    "sigma",
    "varsigma",
    "tau",
    "upsilon",
    "phi",
    "varphi",
    "chi",
    "psi",
    "omega",
    "Gamma",
    "Delta",
    "Theta",
    "Lambda",
    "Xi",
    "Pi",
    "Sigma",
    "Upsilon",
    "Phi",
    "Psi",
    "Omega",
    "ell",
    "hbar",
    "imath",
    "jmath",
];

/// Commands that set a letter in another alphabet, which makes it another symbol.
const FONTS: [&str; 11] = [
    "mathbb",
    "mathcal",
    "mathbf",
    "boldsymbol",
    "bm",
    "mathfrak",
    "mathscr",
    "mathsf",
    "mathit",
    "mathtt",
    "pmb",
];

/// Commands that decorate a letter. A decorated letter that has no meaning of its own is read
/// as the letter under it.
const ACCENTS: [&str; 13] = [
    "hat",
    "widehat",
    "tilde",
    "widetilde",
    "bar",
    "overline",
    "dot",
    "ddot",
    "vec",
    "check",
    "breve",
    "acute",
    "grave",
];

/// Commands that write a name in upright letters. The name is a symbol.
const NAMES: [&str; 2] = ["operatorname", "mathrm"];

/// How a name ends when a star above the letter is part of it, as in `f^{\star}`.
const STAR: &str = r"^{\star}";

/// Commands whose argument is prose or a setting, not mathematics.
const TEXT: [&str; 15] = [
    "text",
    "textbf",
    "textit",
    "textrm",
    "textsf",
    "texttt",
    "textnormal",
    "mbox",
    "hbox",
    "tag",
    "label",
    "color",
    "hspace",
    "vspace",
    "begin",
];

/// Commands that are followed by a length written without braces, as in `\mkern3mu`.
const SPACES: [&str; 5] = ["kern", "mkern", "mskip", "hskip", "\\"];

/// Commands that are followed by a delimiter.
const SIZES: [&str; 15] = [
    "left", "right", "middle", "big", "Big", "bigg", "Bigg", "bigl", "bigr", "Bigl", "Bigr", "biggl", "biggr", "Biggl", "Biggr",
];

/// One symbol as it occurs in a formula.
#[derive(Clone, Debug, PartialEq)]
pub struct Atom {
    /// Where the symbol is written, without its subscripts and superscripts.
    pub span: Range<usize>,
    /// Where it is written together with its subscripts, superscripts and primes.
    pub extent: Range<usize>,
    /// The symbol is the whole of a script written without braces, as `i` is in `x_i`.
    pub bare_script: bool,
    /// The symbol directly follows a command and may be its argument, as `a` is in `\frac a b`.
    pub after_command: bool,
    /// The spelling it was recognised under, or its plainest spelling when it is unknown.
    pub key: String,
    pub known: bool,
}

/// An identifier before its scripts are looked at.
struct Ident {
    key: String,
    /// The key without its outer accent.
    plain: Option<String>,
    /// An upright name such as `\operatorname{tr}`.
    name: bool,
    /// Index of the token after the identifier.
    next: usize,
}

struct Scanner {
    tokens: Vec<Token>,
    /// For each opening brace, the index of the brace that closes it.
    close: Vec<usize>,
}

impl Scanner {
    fn new(tex: &str) -> Scanner {
        let tokens = lex(tex);
        let mut close = vec![0; tokens.len()];
        let mut open = Vec::new();
        for (i, token) in tokens.iter().enumerate() {
            match token.tok {
                Tok::Open => open.push(i),
                Tok::Close => {
                    if let Some(start) = open.pop() {
                        close[start] = i;
                    }
                }
                _ => {}
            }
        }
        // An unclosed brace runs to the end of the formula.
        for start in open {
            close[start] = tokens.len();
        }
        Scanner { tokens, close }
    }

    /// The argument that starts at token `i`: its contents and the index of the token after it.
    fn arg(&self, i: usize) -> Option<(Range<usize>, usize)> {
        match self.tokens.get(i)?.tok {
            Tok::Open => Some((i + 1..self.close[i], (self.close[i] + 1).min(self.tokens.len()))),
            _ => Some((i..i + 1, i + 1)),
        }
    }

    /// The identifier that starts at token `i`, if one does.
    fn ident(&self, i: usize) -> Option<Ident> {
        let ident = |key: String, next: usize| Ident {
            key,
            plain: None,
            name: false,
            next,
        };
        match &self.tokens.get(i)?.tok {
            Tok::Char(c) if c.is_ascii_alphabetic() => Some(ident(c.to_string(), i + 1)),
            Tok::Cmd(name) if LETTERS.contains(&name.as_str()) => Some(ident(format!("\\{name}"), i + 1)),
            Tok::Cmd(name) if FONTS.contains(&name.as_str()) => {
                let (inner, next) = self.arg(i + 1)?;
                self.only_ident(inner.clone())
                    .map(|one| one.key)
                    .or_else(|| self.letters(inner))
                    .map(|inner| ident(format!("\\{name}{{{inner}}}"), next))
            }
            Tok::Cmd(name) if ACCENTS.contains(&name.as_str()) => {
                let (inner, next) = self.arg(i + 1)?;
                let one = self.only_ident(inner)?;
                Some(Ident {
                    key: format!("\\{name}{{{}}}", one.key),
                    plain: Some(one.plain.unwrap_or(one.key)),
                    name: false,
                    next,
                })
            }
            Tok::Cmd(name) if NAMES.contains(&name.as_str()) => {
                let (inner, next) = self.arg(i + 1)?;
                let letters = self.letters(inner)?;
                Some(Ident {
                    key: format!("\\{name}{{{letters}}}"),
                    plain: None,
                    name: true,
                    next,
                })
            }
            _ => None,
        }
    }

    /// The identifier that fills the token range exactly.
    fn only_ident(&self, range: Range<usize>) -> Option<Ident> {
        // A braced accent argument such as `\hat{\beta}` arrives without its braces; a bare one
        // such as `\hat\mathbf{x}` arrives as the command alone and takes its own argument.
        let one = self.ident(range.start)?;
        (one.next >= range.end).then_some(one)
    }

    /// The contents of the range when it holds only Latin letters.
    fn letters(&self, range: Range<usize>) -> Option<String> {
        let mut out = String::new();
        for token in &self.tokens[range] {
            match token.tok {
                Tok::Char(c) if c.is_ascii_alphabetic() => out.push(c),
                _ => return None,
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// Canonical spelling of a token range, used to compare subscripts.
    fn spelling(&self, range: Range<usize>) -> String {
        let mut out = String::new();
        let mut after_command = false;
        for token in &self.tokens[range] {
            match &token.tok {
                Tok::Cmd(name) => {
                    out.push('\\');
                    out.push_str(name);
                    after_command = name.chars().all(|c| c.is_ascii_alphabetic());
                    continue;
                }
                Tok::Char(c) => {
                    if after_command && c.is_ascii_alphabetic() {
                        out.push(' ');
                    }
                    out.push(*c);
                }
                Tok::Open => out.push('{'),
                Tok::Close => out.push('}'),
                Tok::Sub => out.push('_'),
                Tok::Sup => out.push('^'),
            }
            after_command = false;
        }
        out
    }

    /// Whether a superscript is the star that marks an optimum or the truth, as in `f^\star`.
    fn is_star(&self, range: Range<usize>) -> bool {
        matches!(&self.tokens[range], [token] if matches!(&token.tok, Tok::Cmd(name) if name == "star"))
    }

    /// Whether a subscript is a fixed label (`1`, `\max`, `\text{test}`) and not an index.
    fn is_label(&self, range: Range<usize>) -> bool {
        let mut found = Vec::new();
        self.walk(range, &|_| false, &mut found, true);
        found.is_empty()
    }

    /// Collect the symbols in a token range. `known` says whether a spelling has a meaning
    /// here; it decides how much of an accented or subscripted letter is one symbol.
    fn walk(&self, range: Range<usize>, known: &dyn Fn(&str) -> bool, out: &mut Vec<Atom>, skip_names: bool) {
        let mut i = range.start;
        while i < range.end {
            if let Some(ident) = self.ident(i).filter(|ident| ident.next <= range.end) {
                // Scripts and primes that follow, in any order.
                let mut j = ident.next;
                let mut sub = None;
                let mut sups = Vec::new();
                while j < range.end {
                    match self.tokens[j].tok {
                        Tok::Sub | Tok::Sup => {
                            let Some((inner, next)) = self.arg(j + 1).filter(|(_, next)| *next <= range.end) else {
                                break;
                            };
                            if self.tokens[j].tok == Tok::Sub {
                                sub = Some(inner);
                            } else {
                                sups.push(inner);
                            }
                            j = next;
                        }
                        Tok::Char('\'') => j += 1,
                        _ => break,
                    }
                }
                let span = self.tokens[i].span.start..self.tokens[ident.next - 1].span.end;
                let extent = span.start..self.tokens[j - 1].span.end;
                let before = i.checked_sub(1).map(|b| &self.tokens[b].tok);
                let bare_script = matches!(before, Some(Tok::Sub | Tok::Sup));
                let after_command = matches!(before, Some(Tok::Cmd(name)) if name.chars().all(|c| c.is_ascii_alphabetic()));
                let with_sub = |key: &str| sub.clone().map(|range| format!("{key}_{{{}}}", self.spelling(range)));
                let starred = sups.iter().any(|sup| self.is_star(sup.clone()));
                let with_star = |key: &str| starred.then(|| format!("{key}{STAR}"));
                // From the most specific reading to the plainest.
                let mut readings: Vec<(String, bool)> = Vec::new();
                for key in std::iter::once(&ident.key).chain(&ident.plain) {
                    readings.extend(with_star(key).map(|key| (key, false)));
                    readings.extend(with_sub(key).map(|key| (key, true)));
                    readings.push((key.clone(), false));
                }
                let hit = readings.iter().find(|(key, _)| known(key));
                let sub_is_part = hit.is_some_and(|(_, takes_sub)| *takes_sub);
                if !(skip_names && ident.name) {
                    out.push(match hit {
                        Some((key, _)) => Atom {
                            span,
                            extent,
                            bare_script,
                            after_command,
                            key: key.clone(),
                            known: true,
                        },
                        None => Atom {
                            span,
                            extent,
                            bare_script,
                            after_command,
                            key: ident.key.clone(),
                            known: false,
                        },
                    });
                }
                // An upright name in a script, as in `R_{\mathrm{test}}` or
                // `\lambda^{\mathrm{opt}}`, is a label and not a symbol.
                if let Some(sub) = sub.filter(|_| !sub_is_part) {
                    self.walk(sub, known, out, true);
                }
                for sup in sups {
                    self.walk(sup, known, out, true);
                }
                i = j;
                continue;
            }
            match &self.tokens[i].tok {
                Tok::Cmd(name) if TEXT.contains(&name.as_str()) => {
                    let mut next = self.arg(i + 1).map(|(_, next)| next).unwrap_or(i + 1);
                    // `\begin{array}{cc}`: the column specification is not mathematics either.
                    if name == "begin"
                        && let Some((env, _)) = self.arg(i + 1)
                        && matches!(self.spelling(env).as_str(), "array" | "subarray" | "tabular")
                    {
                        next = self.arg(next).map(|(_, after)| after).unwrap_or(next);
                    }
                    i = next;
                }
                // `\end{cases}`, and an upright name that is more than letters, such as
                // `\operatorname*{arg\,min}`: neither holds symbols.
                Tok::Cmd(name) if name == "end" || NAMES.contains(&name.as_str()) => {
                    i = self.arg(i + 1).map(|(_, next)| next).unwrap_or(i + 1);
                }
                Tok::Cmd(name) if SIZES.contains(&name.as_str()) => i += 2,
                // A length: `\\[2ex]` between rows, `\kern1em`. Its unit is not a symbol.
                Tok::Cmd(name) if SPACES.contains(&name.as_str()) => {
                    let row_break = name == "\\";
                    i += 1;
                    if row_break && !matches!(self.tokens.get(i).map(|t| &t.tok), Some(Tok::Char('['))) {
                        continue;
                    }
                    // An optional bracket, the number, a unit of two letters, the bracket.
                    let is = |i: usize, test: &dyn Fn(char) -> bool| matches!(self.tokens.get(i).map(|t| &t.tok), Some(Tok::Char(c)) if test(*c));
                    if is(i, &|c| c == '[') {
                        i += 1;
                    }
                    while is(i, &|c| c.is_ascii_digit() || c == '.' || c == '-') {
                        i += 1;
                    }
                    for _ in 0..2 {
                        if is(i, &|c| c.is_ascii_lowercase()) {
                            i += 1;
                        }
                    }
                    if is(i, &|c| c == ']') {
                        i += 1;
                    }
                }
                _ => i += 1,
            }
        }
    }
}

/// The symbols of a formula, in order. `known` says which spellings have a meaning where the
/// formula stands.
pub fn atoms(tex: &str, known: &dyn Fn(&str) -> bool) -> Vec<Atom> {
    let scanner = Scanner::new(tex);
    let mut out = Vec::new();
    scanner.walk(0..scanner.tokens.len(), known, &mut out, false);
    out
}

/// The names of the commands a formula uses, without their backslashes.
pub fn commands(tex: &str) -> Vec<String> {
    lex(tex)
        .into_iter()
        .filter_map(|token| match token.tok {
            Tok::Cmd(name) => Some(name),
            _ => None,
        })
        .collect()
}

/// The symbol that a formula introduces when it stands in a notation list: its first symbol,
/// with its accent, and with its subscript when that is a fixed label. `W_\ell` introduces
/// `W`; `\psi_1` introduces `\psi_{1}`; `f(x; \theta)` introduces `f`.
pub fn head(tex: &str) -> Option<String> {
    let scanner = Scanner::new(tex);
    let end = scanner.tokens.len();
    let mut i = 0;
    while i < end {
        if let Some(ident) = scanner.ident(i) {
            // The scripts that follow, in either order: a star above or a label below is part
            // of the name.
            let mut label = None;
            let mut j = ident.next;
            while let Some(script @ (Tok::Sub | Tok::Sup)) = scanner.tokens.get(j).map(|t| &t.tok)
                && let Some((inner, next)) = scanner.arg(j + 1)
            {
                if *script == Tok::Sup && scanner.is_star(inner.clone()) {
                    return Some(format!("{}{STAR}", ident.key));
                }
                if *script == Tok::Sub && scanner.is_label(inner.clone()) {
                    label = Some(inner);
                }
                j = next;
            }
            return Some(match label {
                Some(sub) => format!("{}_{{{}}}", ident.key, scanner.spelling(sub)),
                None => ident.key,
            });
        }
        i += 1;
    }
    None
}

/// A spelling that the wiki does not use, as a sequence of tokens to look for.
#[derive(Clone, Debug)]
pub struct Pattern {
    /// The pattern as written, and with each script argument in braces.
    variants: Vec<Vec<Tok>>,
}

impl Pattern {
    pub fn new(tex: &str) -> Option<Pattern> {
        let plain: Vec<Tok> = lex(tex).into_iter().map(|t| t.tok).collect();
        if plain.is_empty() {
            return None;
        }
        let mut braced = Vec::new();
        let mut script = false;
        for tok in &plain {
            if script && !matches!(tok, Tok::Open) {
                braced.extend([Tok::Open, tok.clone(), Tok::Close]);
            } else {
                braced.push(tok.clone());
            }
            script = matches!(tok, Tok::Sub | Tok::Sup);
        }
        let variants = if braced == plain { vec![plain] } else { vec![plain, braced] };
        Some(Pattern { variants })
    }

    /// Whether the formula contains the spelling.
    pub fn occurs_in(&self, tex: &str) -> bool {
        let tokens: Vec<Tok> = lex(tex).into_iter().map(|t| t.tok).collect();
        self.variants
            .iter()
            .any(|variant| tokens.windows(variant.len()).any(|window| window == variant.as_slice()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(tex: &str, known: &[&str]) -> Vec<String> {
        atoms(tex, &|key| known.contains(&key))
            .into_iter()
            .map(|a| if a.known { a.key } else { format!("?{}", a.key) })
            .collect()
    }

    #[test]
    fn letters_and_structure() {
        assert_eq!(
            keys(r"\frac{p}{n} \to \gamma \in (0, \infty)", &["p", "n", r"\gamma"]),
            ["p", "n", r"\gamma"]
        );
        assert_eq!(keys(r"X^\top X", &["X"]), ["X", "X"]);
        assert_eq!(keys(r"\sum_{i=1}^n x_i", &["n", "x"]), ["?i", "n", "x", "?i"]);
        assert_eq!(keys(r"\left\lVert x \right\rVert_2 \text{ for all } x", &[]), ["?x", "?x"]);
        assert_eq!(keys(r"\begin{cases} a & \text{if } b \\ c \end{cases}", &["a"]), ["a", "?b", "?c"]);
        assert_eq!(keys(r"\begin{array}{cc} a & b \end{array}", &[]), ["?a", "?b"]);
        assert_eq!(keys(r"a \\[2ex] b \\ c \mkern3mu d", &[]), ["?a", "?b", "?c", "?d"]);
    }

    #[test]
    fn alphabets_accents_and_names() {
        assert_eq!(keys(r"\mathbb{R}^d", &[r"\mathbb{R}", "d"]), [r"\mathbb{R}", "d"]);
        assert_eq!(keys(r"\mathbb R", &[r"\mathbb{R}"]), [r"\mathbb{R}"]);
        assert_eq!(keys(r"\boldsymbol{\theta}", &[]), [r"?\boldsymbol{\theta}"]);
        // An accented letter is its own symbol when it has a meaning, and the letter otherwise.
        assert_eq!(keys(r"\hat\beta", &[r"\hat{\beta}", r"\beta"]), [r"\hat{\beta}"]);
        assert_eq!(keys(r"\hat{y}", &["y"]), ["y"]);
        assert_eq!(keys(r"\hat{y}", &[]), [r"?\hat{y}"]);
        // An accent over an expression decorates nothing in particular.
        assert_eq!(keys(r"\overline{x + y}", &["x", "y"]), ["x", "y"]);
        assert_eq!(keys(r"\operatorname{tr}(A)", &[r"\operatorname{tr}"]), [r"\operatorname{tr}", "?A"]);
        assert_eq!(keys(r"\mathrm{SNR} > 1", &[]), [r"?\mathrm{SNR}"]);
        assert_eq!(keys(r"\operatorname*{arg\,min}_b", &[]), ["?b"]);
    }

    #[test]
    fn subscripts_are_names_only_when_declared() {
        assert_eq!(keys(r"\psi_1 + \psi_2", &[r"\psi_{1}", r"\psi_{2}"]), [r"\psi_{1}", r"\psi_{2}"]);
        assert_eq!(keys(r"\psi_1", &[r"\psi"]), [r"\psi"]);
        assert_eq!(keys(r"W_\ell", &["W", r"\ell"]), ["W", r"\ell"]);
        assert_eq!(keys(r"\beta^{(k)}_j", &[r"\beta", "k", "j"]), [r"\beta", "j", "k"]);
        assert_eq!(
            keys(r"\hat\beta_\lambda", &[r"\hat{\beta}", r"\lambda"]),
            [r"\hat{\beta}", r"\lambda"]
        );
        assert_eq!(
            keys(r"R_X(\hat\beta; \beta)", &["R", "X", r"\beta"]),
            ["R", "X", r"\beta", r"\beta"]
        );
        assert_eq!(
            keys(r"\lambda_{\max}(H) - \lambda", &[r"\lambda_{\max}", r"\lambda", "H"]),
            [r"\lambda_{\max}", "H", r"\lambda"]
        );
        assert_eq!(keys(r"\lVert f \rVert_{L_2} + L", &["f", "L", r"L_{2}"]), ["f", r"L_{2}", "L"]);
        // An upright name in a script is a label.
        assert_eq!(
            keys(r"R_{\mathrm{RF}} + \lambda^{\mathrm{opt}}", &["R", r"\lambda"]),
            ["R", r"\lambda"]
        );
    }

    #[test]
    fn a_star_is_part_of_a_name_only_when_declared() {
        let known = ["f", r"f^{\star}", "x", r"\theta", "t", r"\mu_{\star}", r"\hat{\theta}"];
        assert_eq!(keys(r"f^\star(x) - f(x)", &known), [r"f^{\star}", "x", "f", "x"]);
        assert_eq!(keys(r"f^{\star}", &known), [r"f^{\star}"]);
        assert_eq!(keys(r"\theta^\star_t", &known), [r"\theta", "t"]);
        assert_eq!(keys(r"\hat\theta^\star", &known), [r"\hat{\theta}"]);
        assert_eq!(keys(r"\hat f^\star", &known), [r"f^{\star}"]);
        assert_eq!(keys(r"\mu_\star^2", &known), [r"\mu_{\star}"]);
        assert_eq!(keys(r"f^\star_t", &known), [r"f^{\star}", "t"]);
        assert_eq!(keys(r"g^\star", &known), ["?g"]);
        // Constants and the differential are upright, which keeps them apart from the letters.
        assert_eq!(
            keys(r"\int \mathrm{e}^{-x} \, \mathrm{d}x", &[r"\mathrm{e}", r"\mathrm{d}", "x"]),
            [r"\mathrm{e}", "x", r"\mathrm{d}", "x"]
        );
        assert_eq!(head(r"f^\star").as_deref(), Some(r"f^{\star}"));
        assert_eq!(head(r"\theta^{\star}_t").as_deref(), Some(r"\theta^{\star}"));
        assert_eq!(head(r"\mu_\star^2").as_deref(), Some(r"\mu_{\star}"));
        assert_eq!(head(r"\tilde{O}").as_deref(), Some(r"\tilde{O}"));
        assert_eq!(head(r"W^{(l)}").as_deref(), Some("W"));
        assert_eq!(head(r"L_2").as_deref(), Some(r"L_{2}"));
        assert_eq!(head(r"\lambda_{\max}").as_deref(), Some(r"\lambda_{\max}"));
    }

    #[test]
    fn heads() {
        assert_eq!(head(r"f(x; \theta)").as_deref(), Some("f"));
        assert_eq!(head(r"\gamma = p/n").as_deref(), Some(r"\gamma"));
        assert_eq!(head(r"W_\ell").as_deref(), Some("W"));
        assert_eq!(head(r"\psi_1 = N/d").as_deref(), Some(r"\psi_{1}"));
        assert_eq!(head(r"\lambda_{\max}").as_deref(), Some(r"\lambda_{\max}"));
        assert_eq!(head(r"n_{\text{test}}").as_deref(), Some(r"n_{\text{test}}"));
        assert_eq!(head(r"\hat\beta").as_deref(), Some(r"\hat{\beta}"));
        assert_eq!(head(r"\mathcal{L}(\theta)").as_deref(), Some(r"\mathcal{L}"));
        assert_eq!(head(r"\lVert \cdot \rVert"), None);
    }

    #[test]
    fn spans_point_at_the_symbol() {
        let tex = r"\hat{\beta}_j + x";
        let found = atoms(tex, &|_| true);
        let written: Vec<&str> = found.iter().map(|a| &tex[a.span.clone()]).collect();
        assert_eq!(written, [r"\hat{\beta}", "x"]);

        // The extent takes the scripts and primes along; a bare script is marked as one.
        let tex = r"f'_i(x^2) + \frac a b";
        let found = atoms(tex, &|_| false);
        let extents: Vec<&str> = found.iter().map(|a| &tex[a.extent.clone()]).collect();
        assert_eq!(extents, ["f'_i", "i", "x^2", "a", "b"]);
        let bare: Vec<bool> = found.iter().map(|a| a.bare_script).collect();
        assert_eq!(bare, [false, true, false, false, false]);
        let risky: Vec<bool> = found.iter().map(|a| a.after_command).collect();
        assert_eq!(risky, [false, false, false, true, false]);
    }

    #[test]
    fn unwanted_spellings() {
        let transpose = Pattern::new("^T").unwrap();
        assert!(transpose.occurs_in("X^T X"));
        assert!(transpose.occurs_in("X^{T}"));
        assert!(!transpose.occurs_in(r"X^\top"));
        assert!(!transpose.occurs_in("x^{T_0}"));
        assert!(!transpose.occurs_in("a^{Tb}"));
        let epsilon = Pattern::new(r"\epsilon").unwrap();
        assert!(epsilon.occurs_in(r"y = x + \epsilon"));
        assert!(!epsilon.occurs_in(r"y = x + \varepsilon"));
        assert!(Pattern::new(r"\|").unwrap().occurs_in(r"\|x\|"));
    }
}
