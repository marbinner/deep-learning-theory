//! Diagrams: a `figure` block with a `frame:` line draws a few shapes in a plane, a picture
//! of an idea and not a plot of data. It has no axes and no controls, and the site draws it
//! once, as a small picture that keeps the colours of the light and the dark page.
//!
//! A block is one `key: value` on each line, the shapes in the order in which they are drawn:
//!
//! ```text
//! id: minimum-norm-interpolant
//! title: From zero, gradient descent reaches the interpolant of least norm
//! about: A schematic in the plane of two weights: the line of the weights that fit the data, ...
//! frame: -1 .. 10 | -1 .. 6
//! let: t = 0.15
//! line: (1, 5) (9, 1) | the weights that fit the data
//! dot: (0, 0) | 0 | grey below
//! arrow: (0, 0) (1 + 8*t, 5 - 4*t) | gradient descent | left
//! dot: (1 + 8*t, 5 - 4*t) | the least norm *ŵ* | second right
//! ```
//!
//! `frame: x0 .. x1 | y0 .. y1` is the part of the plane that the picture shows, with `y`
//! upwards; a unit is as long across as up. A point is `(x, y)`, each a formula of numbers and
//! of the `let`s above it (see `formula`). The shapes:
//!
//! - `dot: P | label`, a point;
//! - `line: P P ... | label` and `arrow: P P ... | label`, a path through the points, the
//!   arrow with a head at the last;
//! - `curve: x0 .. x1 | formula in x | label`, the graph of a function, cut where it leaves
//!   the frame or has no value;
//! - `region: P P P ... | label`, a shaded polygon;
//! - `box: P P | label`, a rectangle between two corners, its label inside;
//! - `circle: P | radius | label`, a disc, its label inside;
//! - `text: P | words`, words alone.
//!
//! After the label, a shape may name its colour, `grey`, `second` or `third` (the first hue is
//! the default); `dashed`; and where its label stands, `above`, `below`, `left`, `right` or
//! `center`. In a label, `*w*` sets a variable in italics.

use std::fmt::Write as _;

use crate::chart::{Drawing, esc, marked, px};
use crate::formula::{Expr, formula, leak, range, valid_name};
use crate::{Build, Figure, WIDTH};

/// One idea to a diagram.
const MOST_SHAPES: usize = 20;
/// The size of a label, in pixels, and the radius of a dot.
const TEXT: f64 = 14.0;
const DOT: f64 = 5.0;
/// The length of the head of an arrow.
const HEAD: f64 = 10.0;
/// The points at which a curve is computed.
const POINTS: usize = 241;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Form {
    Dot,
    Line,
    Arrow,
    Curve,
    Region,
    Box,
    Circle,
    Text,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Above,
    Below,
    Left,
    Right,
    Center,
}

struct Shape {
    form: Form,
    /// The points, in the units of the frame. A curve has a point that is not a number where
    /// it is cut.
    points: Vec<(f64, f64)>,
    /// The radius of a circle, in the units of the frame.
    radius: f64,
    label: String,
    place: Place,
    /// The colour: 0 the grey, 1 to 3 the hues of the figures.
    slot: u8,
    dashed: bool,
}

/// A diagram: its frame and its shapes.
pub struct Diagram {
    x: (f64, f64),
    y: (f64, f64),
    shapes: Vec<Shape>,
    /// What the picture shows, for a reader who cannot see it.
    alt: String,
}

/// How the frame stands in a picture: the scale, in pixels to a unit, and where the frame's
/// lower-left corner is.
#[derive(Clone, Copy)]
struct Fit {
    scale: f64,
    left: f64,
    bottom: f64,
}

impl Diagram {
    fn at(&self, fit: Fit, (x, y): (f64, f64)) -> (f64, f64) {
        (fit.left + (x - self.x.0) * fit.scale, fit.bottom - (y - self.y.0) * fit.scale)
    }

    /// The frame scaled to fill `width`, and `height` if one is given, kept in the middle.
    fn fit(&self, width: f64, height: Option<f64>) -> (Fit, f64) {
        let (across, up) = (self.x.1 - self.x.0, self.y.1 - self.y.0);
        let mut scale = width / across;
        let height = match height {
            Some(height) => {
                scale = scale.min(height / up);
                height
            }
            None => up * scale,
        };
        let fit = Fit {
            scale,
            left: (width - across * scale) / 2.0,
            bottom: height - (height - up * scale) / 2.0,
        };
        (fit, height)
    }

    /// The point at which a shape's label stands, before it is moved to its side.
    fn anchor(&self, shape: &Shape) -> (f64, f64) {
        let finite: Vec<(f64, f64)> = shape
            .points
            .iter()
            .copied()
            .filter(|(x, y)| x.is_finite() && y.is_finite())
            .collect();
        let mean = |points: &[(f64, f64)]| {
            let n = points.len().max(1) as f64;
            (
                points.iter().map(|p| p.0).sum::<f64>() / n,
                points.iter().map(|p| p.1).sum::<f64>() / n,
            )
        };
        match shape.form {
            Form::Dot | Form::Text | Form::Circle => finite[0],
            Form::Box | Form::Region => mean(&finite),
            Form::Curve => *finite.last().expect("a curve has a point in its frame"),
            Form::Line | Form::Arrow => {
                // Halfway along the path.
                let lengths: Vec<f64> = finite.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).collect();
                let mut left = lengths.iter().sum::<f64>() / 2.0;
                for (k, length) in lengths.iter().enumerate() {
                    if left <= *length && *length > 0.0 {
                        let t = left / length;
                        let (a, b) = (finite[k], finite[k + 1]);
                        return (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
                    }
                    left -= length;
                }
                finite[0]
            }
        }
    }

    /// Where a label is written, in pixels, and how it is anchored. The label of a line or an
    /// arrow stands off it by as much as its slope needs, so that the words do not cross it.
    fn label_at(&self, fit: Fit, shape: &Shape) -> (f64, f64, &'static str) {
        let (x, y) = self.at(fit, self.anchor(shape));
        let gap = DOT + 5.0;
        let (across, up) = match shape.form {
            Form::Line | Form::Arrow => {
                let (dx, dy) = self.direction(fit, shape);
                let half = label_width(&shape.label) / 2.0;
                let most = 5.0 * TEXT;
                (
                    if dx.abs() > 1e-9 { (dy / dx).abs() * half } else { most }.min(most),
                    if dy.abs() > 1e-9 { (dx / dy).abs() * 0.5 * TEXT } else { most }.min(most),
                )
            }
            _ => (0.0, 0.0),
        };
        match shape.place {
            Place::Above => (x, y - gap - across, "middle"),
            Place::Below => (x, y + gap + across + 0.75 * TEXT, "middle"),
            Place::Left => (x - gap - up, y + 0.35 * TEXT, "end"),
            Place::Right => (x + gap + up, y + 0.35 * TEXT, "start"),
            Place::Center => (x, y + 0.35 * TEXT, "middle"),
        }
    }

    /// The direction in pixels of the piece of a path on which its middle lies.
    fn direction(&self, fit: Fit, shape: &Shape) -> (f64, f64) {
        let middle = self.anchor(shape);
        let points = &shape.points;
        let piece = points
            .windows(2)
            .find(|w| {
                let (a, b) = (w[0], w[1]);
                let cross = (b.0 - a.0) * (middle.1 - a.1) - (b.1 - a.1) * (middle.0 - a.0);
                let within = (middle.0 - a.0) * (middle.0 - b.0) + (middle.1 - a.1) * (middle.1 - b.1);
                cross.abs() < 1e-9 * (1.0 + (b.0 - a.0).hypot(b.1 - a.1)) && within <= 1e-12
            })
            .unwrap_or(&points[..2]);
        let (a, b) = (self.at(fit, piece[0]), self.at(fit, piece[1]));
        (b.0 - a.0, b.1 - a.1)
    }

    /// The box that a label takes, in pixels.
    fn label_box(&self, fit: Fit, shape: &Shape) -> (f64, f64, f64, f64) {
        let (x, y, anchor) = self.label_at(fit, shape);
        let width = label_width(&shape.label);
        let left = match anchor {
            "start" => x,
            "end" => x - width,
            _ => x - width / 2.0,
        };
        (left, y - 0.8 * TEXT, left + width, y + 0.25 * TEXT)
    }

    /// The shapes, without their labels.
    fn shapes(&self, out: &mut String, fit: Fit, dot: f64, head: f64) {
        for shape in &self.shapes {
            let dash = if shape.dashed { " stroke-dasharray=\"6 5\"" } else { "" };
            let slot = shape.slot;
            let path = |points: &[(f64, f64)]| {
                let mut d = String::new();
                let mut pen = false;
                for &point in points {
                    if !(point.0.is_finite() && point.1.is_finite()) {
                        pen = false;
                        continue;
                    }
                    let (x, y) = self.at(fit, point);
                    let _ = write!(d, "{}{},{}", if pen { "L" } else { "M" }, px(x), px(y));
                    pen = true;
                }
                d
            };
            match shape.form {
                Form::Dot => {
                    let (x, y) = self.at(fit, shape.points[0]);
                    let _ = write!(
                        out,
                        "<g class=\"fig-dots s{slot}\"><circle cx=\"{}\" cy=\"{}\" r=\"{}\"/></g>",
                        px(x),
                        px(y),
                        px(dot)
                    );
                }
                Form::Line | Form::Curve => {
                    let _ = write!(out, "<path class=\"fig-line s{slot}\" d=\"{}\"{dash}/>", path(&shape.points));
                }
                Form::Arrow => {
                    // The path stops where the head begins, so that its end does not show
                    // through the point of the head.
                    let n = shape.points.len();
                    let (tip, from) = (self.at(fit, shape.points[n - 1]), self.at(fit, shape.points[n - 2]));
                    let (dx, dy) = (tip.0 - from.0, tip.1 - from.1);
                    let length = dx.hypot(dy).max(1e-9);
                    let (ux, uy) = (dx / length, dy / length);
                    let back = head.min(length);
                    let mut d = path(&shape.points[..n - 1]);
                    let _ = write!(d, "L{},{}", px(tip.0 - ux * back), px(tip.1 - uy * back));
                    let _ = write!(out, "<path class=\"fig-line s{slot}\" d=\"{d}\"{dash}/>");
                    let (bx, by) = (tip.0 - ux * back, tip.1 - uy * back);
                    let (wx, wy) = (-uy * back * 0.45, ux * back * 0.45);
                    let _ = write!(
                        out,
                        "<path class=\"fig-head s{slot}\" d=\"M{},{}L{},{}L{},{}Z\"/>",
                        px(tip.0),
                        px(tip.1),
                        px(bx + wx),
                        px(by + wy),
                        px(bx - wx),
                        px(by - wy)
                    );
                }
                Form::Region => {
                    let _ = write!(out, "<path class=\"fig-area s{slot}\" d=\"{}Z\"{dash}/>", path(&shape.points));
                }
                Form::Box => {
                    let (a, b) = (self.at(fit, shape.points[0]), self.at(fit, shape.points[1]));
                    let _ = write!(
                        out,
                        "<rect class=\"fig-box s{slot}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"4\"{dash}/>",
                        px(a.0.min(b.0)),
                        px(a.1.min(b.1)),
                        px((a.0 - b.0).abs()),
                        px((a.1 - b.1).abs())
                    );
                }
                Form::Circle => {
                    let (x, y) = self.at(fit, shape.points[0]);
                    let _ = write!(
                        out,
                        "<circle class=\"fig-box s{slot}\" cx=\"{}\" cy=\"{}\" r=\"{}\"{dash}/>",
                        px(x),
                        px(y),
                        px(shape.radius * fit.scale)
                    );
                }
                Form::Text => {}
            }
        }
    }

    /// The picture, `width` pixels wide and, if given, `height` high, with every label.
    fn picture(&self, width: f64, height: Option<f64>) -> String {
        let (fit, height) = self.fit(width, height);
        let (w, h) = (px(width), px(height));
        let mut out = format!(
            "<svg class=\"fig fig-diagram\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"img\" aria-label=\"{}\">",
            esc(&self.alt)
        );
        self.shapes(&mut out, fit, DOT, HEAD);
        for shape in self.shapes.iter().filter(|shape| !shape.label.is_empty()) {
            let (x, y, anchor) = self.label_at(fit, shape);
            let _ = write!(
                out,
                "<text class=\"fig-label fig-halo\" x=\"{}\" y=\"{}\" text-anchor=\"{anchor}\">{}</text>",
                px(x),
                px(y),
                marked(&shape.label, "<tspan class=\"var\">", "</tspan>")
            );
        }
        out.push_str("</svg>");
        out
    }

    /// The shapes alone, without words, in a picture of the given size.
    pub fn still(&self, width: f64, height: f64) -> String {
        let pad = 4.0;
        let (mut fit, _) = self.fit(width - 2.0 * pad, Some(height - 2.0 * pad));
        fit.left += pad;
        fit.bottom += pad;
        let mut out = format!(
            "<svg class=\"fig fig-thumb fig-diagram\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" aria-hidden=\"true\">"
        );
        self.shapes(&mut out, fit, 3.0, 6.0);
        out.push_str("</svg>");
        out
    }

    /// The legend, the picture and the list of what the labels name.
    pub fn drawing(&self, width: f64, height: Option<f64>) -> Drawing {
        let mut table = String::from("<details class=\"fig-table\"><summary>What the diagram shows</summary><ul>");
        for shape in self.shapes.iter().filter(|shape| !shape.label.is_empty()) {
            let _ = write!(table, "<li>{}</li>", marked(&shape.label, "<i>", "</i>"));
        }
        table.push_str("</ul></details>");
        Drawing {
            legend: String::new(),
            picture: self.picture(width, height),
            table,
        }
    }
}

/// How wide a label is, in pixels, with letters as wide as they are on average.
fn label_width(label: &str) -> f64 {
    label.replace('*', "").chars().count() as f64 * 0.55 * TEXT
}

/// Reads the points of a shape: `(x, y)` one after another, each a formula of the names known.
fn points(text: &str, names: &[(String, usize)], slots: &mut usize, env: &mut Vec<f64>) -> Result<Vec<(f64, f64)>, String> {
    let mut out = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let inner = rest
            .strip_prefix('(')
            .ok_or_else(|| format!("expected a point `(x, y)`, found `{rest}`"))?;
        // The parenthesis that closes the point, and the comma between its two formulas.
        let (mut depth, mut comma, mut close) = (0usize, None, None);
        for (i, c) in inner.char_indices() {
            match c {
                '(' => depth += 1,
                ')' if depth == 0 => {
                    close = Some(i);
                    break;
                }
                ')' => depth -= 1,
                ',' if depth == 0 => comma = comma.or(Some(i)),
                _ => {}
            }
        }
        let close = close.ok_or_else(|| format!("the point `{rest}` has no closing parenthesis"))?;
        let comma = comma.filter(|&comma| comma < close).ok_or_else(|| {
            format!(
                "a point is `(x, y)`, two formulas with a comma between them: `({}`",
                &inner[..=close]
            )
        })?;
        let mut value = |text: &str| -> Result<f64, String> {
            let expr: Expr = formula(text, names, slots)?;
            env.resize(*slots, f64::NAN);
            let value = expr.eval(env);
            if value.is_finite() {
                Ok(value)
            } else {
                Err(format!("`{}` is not a number", text.trim()))
            }
        };
        out.push((value(&inner[..comma])?, value(&inner[comma + 1..close])?));
        rest = inner[close + 1..].trim_start();
    }
    Ok(out)
}

/// Reads a block that has a `frame:` line. What is wrong comes with the line of the block,
/// from 0.
pub(crate) fn read(spec: &str, file: &str) -> Result<Figure, (usize, String)> {
    let (mut id, mut title, mut about, mut frame) = (None, None, None, None);
    // `x` stands in slot 0, for the formula of a curve; the `let`s follow it.
    let mut names: Vec<(String, usize)> = vec![("x".to_string(), 0)];
    let mut slots = 1;
    let mut env = vec![f64::NAN];
    let mut shapes: Vec<(usize, Shape)> = Vec::new();
    for (k, line) in spec.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let fail = |message: String| (k, message);
        let (key, value) = line
            .split_once(':')
            .map(|(key, value)| (key.trim(), value.trim()))
            .ok_or_else(|| fail(format!("expected `key: value`, found `{}`", line.trim())))?;
        let form = match key {
            "id" => {
                let good = !value.is_empty() && value.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
                if !good {
                    return Err(fail("an `id` is lower-case-with-hyphens".to_string()));
                }
                id = Some(value.to_string());
                continue;
            }
            "title" => {
                title = Some(value.to_string());
                continue;
            }
            "about" => {
                about = Some(value.to_string());
                continue;
            }
            "frame" => {
                let (across, up) = value
                    .split_once('|')
                    .ok_or_else(|| fail("a frame is `x0 .. x1 | y0 .. y1`".to_string()))?;
                let (x, y) = (range(across).map_err(fail)?, range(up).map_err(fail)?);
                let tall = (y.1 - y.0) / (x.1 - x.0);
                if !(0.2..=1.25).contains(&tall) {
                    return Err(fail(format!(
                        "the frame is {} times as high as it is wide; a diagram is at most 1.25 and at least 0.2 times as high as wide",
                        (tall * 100.0).round() / 100.0
                    )));
                }
                frame = Some((x, y));
                continue;
            }
            "let" => {
                let (name, text) = value
                    .split_once('=')
                    .ok_or_else(|| fail("a `let` is `name = formula`".to_string()))?;
                let name = name.trim();
                valid_name(name, &names[1..]).map_err(fail)?;
                let expr = formula(text, &names, &mut slots).map_err(fail)?;
                let slot = slots;
                slots += 1;
                env.resize(slots, f64::NAN);
                env[slot] = expr.eval(&mut env);
                if !env[slot].is_finite() {
                    return Err(fail(format!("`{name}` is not a number")));
                }
                names.push((name.to_string(), slot));
                continue;
            }
            "dot" => Form::Dot,
            "line" => Form::Line,
            "arrow" => Form::Arrow,
            "curve" => Form::Curve,
            "region" => Form::Region,
            "box" => Form::Box,
            "circle" => Form::Circle,
            "text" => Form::Text,
            other => {
                return Err(fail(format!(
                    "a diagram has no `{other}`; its keys are id, title, about, frame, let, dot, line, arrow, curve, region, box, circle and text"
                )));
            }
        };
        let parts: Vec<&str> = value.split('|').map(str::trim).collect();
        // The geometry takes one part, or two for a curve and a circle; then the label and
        // the options.
        let geometry = if matches!(form, Form::Curve | Form::Circle) { 2 } else { 1 };
        if parts.len() < geometry || parts.len() > geometry + 2 {
            return Err(fail(match form {
                Form::Curve => "a curve is `x0 .. x1 | formula in x | label | options`".to_string(),
                Form::Circle => "a circle is `(x, y) | radius | label | options`".to_string(),
                _ => format!("a {key} is `points | label | options`"),
            }));
        }
        let label = parts.get(geometry).copied().unwrap_or("").to_string();
        let mut shape = Shape {
            form,
            points: Vec::new(),
            radius: 0.0,
            label,
            place: match form {
                Form::Dot | Form::Line | Form::Arrow | Form::Curve => Place::Above,
                _ => Place::Center,
            },
            slot: 1,
            dashed: false,
        };
        for option in parts.get(geometry + 1).copied().unwrap_or("").split_whitespace() {
            match option {
                "grey" => shape.slot = 0,
                "second" => shape.slot = 2,
                "third" => shape.slot = 3,
                "dashed" => shape.dashed = true,
                "above" => shape.place = Place::Above,
                "below" => shape.place = Place::Below,
                "left" => shape.place = Place::Left,
                "right" => shape.place = Place::Right,
                "center" => shape.place = Place::Center,
                other => {
                    return Err(fail(format!(
                        "a shape may be `grey`, `second`, `third` or `dashed`, with its label `above`, `below`, `left`, `right` or `center`, not `{other}`"
                    )));
                }
            }
        }
        if form == Form::Curve {
            let (from, to) = range(parts[0]).map_err(fail)?;
            let expr = formula(parts[1], &names, &mut slots).map_err(fail)?;
            env.resize(slots, f64::NAN);
            shape.points = (0..POINTS)
                .map(|i| {
                    let x = from + (to - from) * i as f64 / (POINTS - 1) as f64;
                    env[0] = x;
                    (x, expr.eval(&mut env))
                })
                .collect();
            env[0] = f64::NAN;
        } else {
            shape.points = points(parts[0], &names, &mut slots, &mut env).map_err(fail)?;
            if form == Form::Circle {
                let radius = formula(parts[1], &names, &mut slots).map_err(fail)?;
                env.resize(slots, f64::NAN);
                shape.radius = radius.eval(&mut env);
                if !(shape.radius.is_finite() && shape.radius > 0.0) {
                    return Err(fail(format!("the radius `{}` is not a positive number", parts[1])));
                }
            }
        }
        let wanted = match form {
            Form::Dot | Form::Circle | Form::Text => (1, 1),
            Form::Line | Form::Arrow => (2, usize::MAX),
            Form::Region => (3, usize::MAX),
            Form::Box => (2, 2),
            Form::Curve => (0, usize::MAX),
        };
        if shape.points.len() < wanted.0 || shape.points.len() > wanted.1 {
            return Err(fail(match wanted {
                (1, 1) => format!("a {key} has one point"),
                (2, 2) => "a box has two points, its opposite corners".to_string(),
                (least, _) => format!("a {key} has at least {least} points"),
            }));
        }
        if form == Form::Text && shape.label.is_empty() {
            return Err(fail("a `text` has words after its point".to_string()));
        }
        shapes.push((k, shape));
    }
    let missing = |what: &str| (0, format!("a diagram needs a `{what}:` line"));
    let id = id.ok_or_else(|| missing("id"))?;
    let title = title.filter(|t| !t.is_empty()).ok_or_else(|| missing("title"))?;
    let about = about.ok_or_else(|| missing("about"))?;
    if about.chars().count() < 80 {
        return Err((
            0,
            "`about` says what the diagram shows and which notes it is drawn from, in at least 80 characters".to_string(),
        ));
    }
    let (x, y) = frame.ok_or_else(|| missing("frame"))?;
    if shapes.is_empty() {
        return Err((
            0,
            "a diagram needs a shape: a dot, a line, an arrow, a curve, a region, a box, a circle or a text".to_string(),
        ));
    }
    if shapes.len() > MOST_SHAPES {
        return Err((
            shapes[MOST_SHAPES].0,
            format!("a diagram has at most {MOST_SHAPES} shapes: one idea to a diagram"),
        ));
    }
    let inside = |(px, py): (f64, f64)| {
        let (sx, sy) = ((x.1 - x.0) * 1e-9, (y.1 - y.0) * 1e-9);
        px >= x.0 - sx && px <= x.1 + sx && py >= y.0 - sy && py <= y.1 + sy
    };
    for (k, shape) in &mut shapes {
        if shape.form == Form::Curve {
            // A curve is cut where it leaves the frame.
            for point in &mut shape.points {
                if !point.1.is_finite() || !inside(*point) {
                    point.1 = f64::NAN;
                }
            }
            if shape.points.iter().all(|point| point.1.is_nan()) {
                return Err((*k, "the curve has no point within the frame".to_string()));
            }
        } else if let Some(&(px, py)) = shape.points.iter().find(|&&point| !inside(point)) {
            return Err((
                *k,
                format!(
                    "the point ({}, {}) lies outside the frame",
                    (px * 1000.0).round() / 1000.0,
                    (py * 1000.0).round() / 1000.0
                ),
            ));
        }
    }
    let mut alt = format!("{}.", marked(&title, "", "").trim_end_matches('.'));
    let labels: Vec<String> = shapes
        .iter()
        .filter(|(_, shape)| !shape.label.is_empty())
        .map(|(_, shape)| marked(&shape.label, "", ""))
        .collect();
    if !labels.is_empty() {
        let _ = write!(alt, " It shows {}.", labels.join("; "));
    }
    let lines: Vec<usize> = shapes.iter().map(|(k, _)| *k).collect();
    let diagram = Diagram {
        x,
        y,
        shapes: shapes.into_iter().map(|(_, shape)| shape).collect(),
        alt,
    };
    // At the width at which the site draws it, every label stands within the picture.
    let (fit, height) = diagram.fit(WIDTH, None);
    for (shape, k) in diagram.shapes.iter().zip(lines) {
        if shape.label.is_empty() {
            continue;
        }
        let (left, top, right, bottom) = diagram.label_box(fit, shape);
        let side = if left < 0.0 {
            Some("left")
        } else if right > WIDTH {
            Some("right")
        } else if top < 0.0 {
            Some("top")
        } else if bottom > height {
            Some("bottom")
        } else {
            None
        };
        if let Some(side) = side {
            return Err((
                k,
                format!(
                    "the label `{}` runs out of the picture at the {side}: place it on another side of its shape, shorten it, or widen the frame",
                    shape.label
                ),
            ));
        }
    }
    Ok(Figure {
        id: leak(id),
        title: leak(title),
        about: leak(about),
        file: leak(file.to_string()),
        controls: &[],
        sampled: false,
        build: Build::Diagram(Box::leak(Box::new(diagram))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = "id: test-minimum-norm
title: From zero, gradient descent reaches the interpolant of least norm
about: A schematic in the plane of two weights: the line of the weights that fit the data, and the path of gradient descent from zero.
frame: -1 .. 10 | -1 .. 6
let: t = 0.15
line: (1, 5) (9, 1) | the weights that fit the data | right
dot: (0, 0) | 0 | grey below
arrow: (0, 0) (1 + 8*t, 5 - 4*t) | gradient descent | left
dot: (1 + 8*t, 5 - 4*t) | the least norm *ŵ* | second right
region: (5, 0) (9, 0) (9, 1.5) | | third
curve: 0 .. 9 | 3 + sin(x) | | grey dashed
";

    fn diagram(figure: &Figure) -> &Diagram {
        match figure.build {
            Build::Diagram(diagram) => diagram,
            _ => panic!("not a diagram"),
        }
    }

    #[test]
    fn a_block_with_a_frame_draws_its_shapes() {
        let figure = read(SPEC, "wiki/x.md").unwrap();
        assert_eq!(figure.kind(), "Diagram");
        assert!(figure.controls.is_empty() && !figure.sampled);
        let d = diagram(&figure);
        assert_eq!(d.shapes.len(), 6);
        // The `let` is used in the coordinates: the foot of the perpendicular from zero.
        let foot = d.shapes[3].points[0];
        assert!((foot.0 - 2.2).abs() < 1e-12 && (foot.1 - 4.4).abs() < 1e-12);
        let picture = d.picture(WIDTH, None);
        assert!(
            picture.starts_with("<svg class=\"fig fig-diagram\" viewBox=\"0 0 720 458.2\""),
            "{picture}"
        );
        assert!(picture.contains("class=\"fig-head s1\"") && picture.contains("class=\"fig-area s3\""));
        assert!(picture.contains("stroke-dasharray=\"6 5\"") && picture.contains("<g class=\"fig-dots s0\">"));
        assert!(picture.contains("the least norm <tspan class=\"var\">ŵ</tspan>"));
        assert!(picture.contains("aria-label=\"From zero, gradient descent reaches the interpolant of least norm. It shows the weights that fit the data; 0; gradient descent; the least norm ŵ.\""));
        assert_eq!(picture.matches("<text").count(), 4);
        assert!(!picture.contains("NaN") && !picture.contains("inf"));
        // A unit is as long across as up: the zero dot sits one unit in from the left and up
        // from the bottom.
        let unit = WIDTH / 11.0;
        assert!(picture.contains(&format!("cx=\"{}\" cy=\"{}\"", px(unit), px(458.2 - unit))));
        let still = d.still(168.0, 96.0);
        assert!(still.starts_with("<svg class=\"fig fig-thumb fig-diagram\" viewBox=\"0 0 168 96\""));
        assert!(!still.contains("<text") && !still.contains("NaN"));
        let drawing = d.drawing(1040.0, Some(600.0));
        assert!(drawing.picture.contains("viewBox=\"0 0 1040 600\"") && drawing.legend.is_empty());
        assert!(drawing.table.contains("<li>the least norm <i>ŵ</i></li>"));
    }

    #[test]
    fn a_curve_is_cut_where_it_leaves_the_frame() {
        let spec = SPEC.replace("curve: 0 .. 9 | 3 + sin(x) | | grey dashed", "curve: -1 .. 10 | x^2 / 4 | | grey");
        let figure = read(&spec, "f").unwrap();
        let curve = &diagram(&figure).shapes[5].points;
        assert!(curve.iter().any(|p| p.1.is_nan()) && curve.iter().any(|p| p.1.is_finite()));
        let path = diagram(&figure).picture(WIDTH, None);
        assert!(!path.contains("NaN"));
    }

    #[test]
    fn mistakes_are_named_at_their_line() {
        let wrong = |from: &str, to: &str| read(&SPEC.replace(from, to), "f").map(|_| ()).unwrap_err();
        assert_eq!(wrong("frame: -1 .. 10 | -1 .. 6", "frame: -1 .. 10").0, 3);
        assert!(
            wrong("frame: -1 .. 10 | -1 .. 6", "frame: 0 .. 1 | 0 .. 9")
                .1
                .contains("times as high")
        );
        assert!(
            wrong("(9, 1) | the weights", "(12, 1) | the weights")
                .1
                .contains("(12, 1) lies outside the frame")
        );
        assert!(wrong("| grey below", "| purple").1.contains("not `purple`"));
        assert!(wrong("line: (1, 5) (9, 1)", "line: (1, 5)").1.contains("at least 2 points"));
        assert!(wrong("dot: (0, 0)", "dot: (0, 0) (1, 1)").1.contains("one point"));
        assert!(wrong("dot: (0, 0)", "dot: (0 0)").1.contains("two formulas with a comma"));
        assert!(
            wrong("1 + 8*t, 5 - 4*t) | gradient", "1 + 8*u, 5 - 4*t) | gradient")
                .1
                .contains('u')
        );
        assert!(wrong("line: (1, 5)", "wedge: (1, 5)").1.contains("no `wedge`"));
        assert!(
            wrong(
                "| the weights that fit the data | right",
                "| every weight vector that fits the training data exactly | right"
            )
            .1
            .contains("runs out of the picture at the right")
        );
        assert!(
            wrong("curve: 0 .. 9 | 3 + sin(x)", "curve: 0 .. 9 | 30 + x")
                .1
                .contains("no point within the frame")
        );
        assert_eq!(wrong("frame: -1 .. 10 | -1 .. 6\n", "").1, "a diagram needs a `frame:` line");
        let many = format!("{SPEC}{}", "dot: (1, 1)\n".repeat(15));
        assert!(read(&many, "f").map(|_| ()).unwrap_err().1.contains("at most 20 shapes"));
    }

    #[test]
    fn a_figure_block_with_a_frame_is_a_diagram() {
        crate::formula::forget();
        let figure = crate::formula::define(SPEC, "wiki/x.md").unwrap();
        assert!(figure.is_written_in_a_note() && figure.is_diagram());
        assert_eq!(crate::find("test-minimum-norm").map(|f| f.id), Some("test-minimum-norm"));
        let answer = crate::respond("test-minimum-norm\nwidth=500\nheight=400\npart=picture").unwrap();
        assert!(answer.starts_with("<svg class=\"fig fig-diagram\" viewBox=\"0 0 500 400\""));
        assert!(figure.thumbnail().contains("fig-thumb") && figure.card("x/", "w", true).contains("Diagram"));
        crate::formula::forget();
    }
}
