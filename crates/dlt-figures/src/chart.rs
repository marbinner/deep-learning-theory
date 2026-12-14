//! A chart as data, and its drawing: a legend, an SVG picture and a table of the same numbers.
//!
//! The drawing is an HTML fragment without any script. Colours and type come from the site's
//! stylesheet through class names, so one fragment serves the light and the dark page. The
//! picture carries the numbers under the pointer in a `data-hover` attribute, from which the
//! site's script draws the crosshair and the readout.

use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq)]
pub enum Scale {
    Linear,
    Log,
}

/// In titles and names, `*p*` marks a variable, which is set in italics.
pub struct Axis {
    pub title: String,
    pub min: f64,
    pub max: f64,
    pub scale: Scale,
    pub ticks: Vec<f64>,
}

impl Axis {
    /// Where a value lies between the ends of the axis: 0 at the minimum, 1 at the maximum.
    fn place(&self, value: f64) -> f64 {
        match self.scale {
            Scale::Linear => (value - self.min) / (self.max - self.min),
            Scale::Log => (value / self.min).ln() / (self.max / self.min).ln(),
        }
    }

    /// A value in the units in which the axis is even: itself, or its logarithm.
    fn even(&self, value: f64) -> f64 {
        match self.scale {
            Scale::Linear => value,
            Scale::Log => value.ln(),
        }
    }

    fn uneven(&self, even: f64) -> f64 {
        match self.scale {
            Scale::Linear => even,
            Scale::Log => even.exp(),
        }
    }

    /// The same axis over another stretch, with about `most` round numbers along it.
    fn over(&self, (min, max): (f64, f64), most: usize) -> Axis {
        Axis {
            title: self.title.clone(),
            min,
            max,
            scale: self.scale,
            ticks: ticks(self.scale, min, max, most),
        }
    }

    /// The axis widened to hold `values`, with a little room beyond the farthest of them,
    /// but by no more than `FARTHEST` times its length on either side.
    fn reach(&self, values: impl Iterator<Item = f64>) -> (f64, f64) {
        let (min, max) = (self.even(self.min), self.even(self.max));
        let (mut low, mut high) = (min, max);
        for value in values.map(|value| self.even(value)).filter(|value| value.is_finite()) {
            low = low.min(value);
            high = high.max(value);
        }
        let room = 0.04 * (high - low);
        let farthest = FARTHEST * (max - min);
        (
            if low < min {
                self.uneven((low - room).max(min - farthest))
            } else {
                self.min
            },
            if high > max {
                self.uneven((high + room).min(max + farthest))
            } else {
                self.max
            },
        )
    }

    /// The stretch nearest to `asked` that lies within `reach` and is not shorter than the
    /// closest view allows. What cannot be read as a stretch gives the axis itself.
    fn fit(&self, asked: (f64, f64), reach: (f64, f64)) -> (f64, f64) {
        let (far_low, far_high) = (self.even(reach.0), self.even(reach.1));
        let (a, b) = (self.even(asked.0), self.even(asked.1));
        if !a.is_finite() || !b.is_finite() || a == b {
            return (self.min, self.max);
        }
        let least = CLOSEST * (self.even(self.max) - self.even(self.min));
        let length = (a - b).abs().clamp(least, far_high - far_low);
        let mut low = (a + b) / 2.0 - length / 2.0;
        low = low.max(far_low).min(far_high - length);
        (self.uneven(low), self.uneven(low + length))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mark {
    /// A curve.
    Line,
    /// One dot at each column of the chart.
    Dots,
    /// The region between the curve and the base.
    Area,
}

/// A name written inside the plot, at a place given in the units of the axes.
pub struct Label {
    pub x: f64,
    pub y: f64,
    pub text: String,
}

pub struct Series {
    pub name: String,
    /// The colour: 0 is the grey of what is shown for comparison, 1 to 3 are the hues.
    pub slot: u8,
    pub mark: Mark,
    /// What is drawn for a line or an area. A point that is not a number ends one piece of
    /// the curve and starts the next.
    pub curve: Vec<(f64, f64)>,
    /// The lower edge of an area, point for point under `curve`. Empty: the axis.
    pub base: Vec<f64>,
    /// The value at each column of the chart, for the readout, the table and the dots.
    pub values: Vec<Option<f64>>,
    pub label: Option<Label>,
}

/// A straight reference line across the plot.
pub struct Rule {
    pub at: f64,
    pub vertical: bool,
    pub label: String,
}

/// One position on the horizontal axis at which every series is read off.
pub struct Column {
    pub x: f64,
    /// What identifies the position, one text for each entry of `Chart::lead`.
    pub cells: Vec<String>,
}

pub struct Chart {
    pub x: Axis,
    pub y: Axis,
    /// The headings of the cells that identify a column, such as `*p*/*n*`.
    pub lead: Vec<String>,
    pub columns: Vec<Column>,
    pub series: Vec<Series>,
    pub rules: Vec<Rule>,
    /// What the picture shows, for a reader who cannot see it.
    pub alt: String,
}

pub fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// Text with its variables in italics, between the given opening and closing tags.
pub fn marked(text: &str, open: &str, close: &str) -> String {
    let mut out = String::new();
    for (i, part) in text.split('*').enumerate() {
        if i % 2 == 1 {
            let _ = write!(out, "{open}{}{close}", esc(part));
        } else {
            out.push_str(&esc(part));
        }
    }
    out
}

fn plain(text: &str) -> String {
    text.replace('*', "")
}

/// A number as a reader wants it: three digits or so, and a sign for what has no value.
pub fn number(value: f64) -> String {
    let size = value.abs();
    if !value.is_finite() {
        "∞".to_string()
    } else if size >= 1e6 {
        format!("{value:.1e}")
    } else if size >= 100.0 {
        format!("{value:.0}")
    } else if size >= 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    }
}

/// A tick label: the number without the zeros that say nothing.
fn tick(value: f64) -> String {
    let text = format!("{value:.6}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-0" {
        "0".to_string()
    } else {
        text.to_string()
    }
}

/// A coordinate in the picture, to a tenth of a pixel.
pub(crate) fn px(value: f64) -> String {
    let text = format!("{value:.1}");
    match text.strip_suffix(".0") {
        Some("-0") => "0".to_string(),
        Some(whole) => whole.to_string(),
        None => text,
    }
}

fn json_text(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// The part of the plane that a picture shows: the two ends of each axis.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct View {
    pub x: (f64, f64),
    pub y: (f64, f64),
}

/// How many times its own length an axis may be followed beyond its ends, where the data
/// goes on: a curve that runs off to infinity is not followed all the way.
const FARTHEST: f64 = 50.0;

/// The closest view shows this part of an axis.
const CLOSEST: f64 = 1e-3;

impl Chart {
    /// The view that the figure sets itself.
    pub fn home(&self) -> View {
        View {
            x: (self.x.min, self.x.max),
            y: (self.y.min, self.y.max),
        }
    }

    /// The farthest view: the axes as the figure sets them, widened to hold all of its data.
    pub fn reach(&self) -> View {
        let curves = || self.series.iter().flat_map(|series| series.curve.iter().copied());
        let read = || {
            self.series
                .iter()
                .flat_map(|series| series.values.iter().flatten().chain(&series.base).copied())
        };
        View {
            x: self
                .x
                .reach(curves().map(|(x, _)| x).chain(self.columns.iter().map(|column| column.x))),
            y: self.y.reach(curves().map(|(_, y)| y).chain(read())),
        }
    }

    /// The view nearest to `asked` that the picture can show: within reach, and not closer
    /// than the closest view.
    pub fn fit(&self, asked: View) -> View {
        let reach = self.reach();
        View {
            x: self.x.fit(asked.x, reach.x),
            y: self.y.fit(asked.y, reach.y),
        }
    }

    /// Whether `view` is the view of the figure itself, as far as a reader can tell.
    fn is_home(&self, view: View) -> bool {
        let same = |axis: &Axis, (min, max): (f64, f64)| {
            let length = axis.even(axis.max) - axis.even(axis.min);
            (axis.even(min) - axis.even(axis.min)).abs() <= 1e-9 * length && (axis.even(max) - axis.even(axis.max)).abs() <= 1e-9 * length
        };
        same(&self.x, view.x) && same(&self.y, view.y)
    }
}

/// Round numbers along an axis from `min` to `max`: about `most` of them, and at least two
/// wherever the stretch is long enough to hold two.
pub(crate) fn ticks(scale: Scale, min: f64, max: f64, most: usize) -> Vec<f64> {
    let most = most.max(2);
    if scale == Scale::Log {
        let (first, last) = (min.log10().floor() as i32, max.log10().ceil() as i32);
        let within = |value: &f64| *value >= min * (1.0 - 1e-9) && *value <= max * (1.0 + 1e-9);
        let fine: Vec<f64> = (first..=last)
            .flat_map(|power| [1.0, 2.0, 5.0].map(|digit| digit * 10f64.powi(power)))
            .filter(within)
            .collect();
        if (3..=most).contains(&fine.len()) {
            return fine;
        }
        if fine.len() > most {
            let tens: Vec<f64> = (first..=last).map(|power| 10f64.powi(power)).filter(within).collect();
            let from = if tens.len() >= 2 { tens } else { fine };
            let stride = from.len().div_ceil(most);
            return from.into_iter().step_by(stride).collect();
        }
        // Less than a decade: the stretch is short enough to be divided evenly.
    }
    // The longest step that is a 1, 2 or 5 and leaves about `most` numbers; a shorter one
    // where that would leave fewer than two.
    let raw = (max - min) / most as f64;
    let power = 10f64.powf(raw.log10().floor());
    let along = |step: f64| -> Vec<f64> {
        let (first, last) = ((min / step - 1e-9).ceil() as i64, (max / step + 1e-9).floor() as i64);
        (first..=last).map(|k| k as f64 * step).collect()
    };
    let steps = [10.0, 5.0, 2.0, 1.0, 0.5, 0.2, 0.1].map(|digit| digit * power);
    let longest = steps.into_iter().rev().find(|step| *step >= raw * (1.0 - 1e-9)).unwrap_or(steps[0]);
    steps
        .into_iter()
        .filter(|step| *step <= longest)
        .map(along)
        .find(|found| found.len() >= 2)
        .unwrap_or_else(|| vec![min, max])
}

/// The parts of a drawing, each an HTML fragment.
pub struct Drawing {
    /// What each colour and mark stands for.
    pub legend: String,
    /// The picture, with the numbers under the pointer in its `data-hover`.
    pub picture: String,
    /// The same numbers as a table.
    pub table: String,
}

/// The drawing for a space of the given width in pixels. Without a height, the picture has
/// the proportions that suit a column of text. Without a view, or with one that the picture
/// cannot show, it shows what the figure sets.
pub fn draw(chart: &Chart, width: f64, height: Option<f64>, view: Option<View>) -> Drawing {
    let mut drawing = Drawing {
        legend: String::new(),
        picture: String::new(),
        table: String::new(),
    };
    legend(&mut drawing.legend, chart);
    picture(&mut drawing.picture, chart, width, height, view);
    table(&mut drawing.table, chart);
    drawing
}

/// The whole drawing as one fragment: the legend, the picture and the table.
pub fn html(chart: &Chart, width: f64, height: Option<f64>) -> String {
    let drawing = draw(chart, width, height, None);
    drawing.legend + &drawing.picture + &drawing.table
}

fn legend(out: &mut String, chart: &Chart) {
    out.push_str("<ul class=\"fig-legend\">");
    for series in &chart.series {
        let key = match series.mark {
            Mark::Line => "line",
            Mark::Dots => "dot",
            Mark::Area => "area",
        };
        let _ = write!(
            out,
            "<li><span class=\"fig-key fig-key-{key} s{}\"></span>{}</li>",
            series.slot,
            marked(&series.name, "<i>", "</i>")
        );
    }
    out.push_str("</ul>");
}

/// How far the drawing of the data may reach beyond the plot at the sides and below.
const EDGE: f64 = 7.0;

/// The width from which names are written on the data.
const LABELLED: f64 = 520.0;

/// No coordinate lies farther from the plot than this many pixels, so that a curve which
/// diverges, or a point far outside a close view, does not produce absurd coordinates.
const FAR: f64 = 50_000.0;

/// The size of a picture, and the margins around the rectangle that holds the data.
struct Frame {
    width: f64,
    height: f64,
    top: f64,
    bottom: f64,
    right: f64,
}

impl Frame {
    fn new(width: f64, height: Option<f64>) -> Frame {
        let width = if width.is_finite() { width } else { 720.0 };
        let width = width.clamp(320.0, 1800.0).round();
        let height = match height.filter(|height| height.is_finite()) {
            Some(height) => height.clamp(240.0, 1200.0).round(),
            None => (width * 0.56).clamp(280.0, 440.0).round(),
        };
        Frame {
            width,
            height,
            top: 46.0,
            bottom: 48.0,
            right: 14.0,
        }
    }
}

/// The rectangle that holds the data, and the axes that say which value lies where in it.
/// Its coordinates start at its top left corner.
struct Plot<'a> {
    x: &'a Axis,
    y: &'a Axis,
    width: f64,
    height: f64,
}

impl Plot<'_> {
    fn at_x(&self, x: f64) -> f64 {
        (self.x.place(x) * self.width).clamp(-FAR, FAR)
    }

    fn at_y(&self, y: f64) -> f64 {
        ((1.0 - self.y.place(y)) * self.height).clamp(-FAR, FAR)
    }

    fn holds_x(&self, x: f64) -> bool {
        x.is_finite() && (-1e-9..=1.0 + 1e-9).contains(&self.x.place(x))
    }

    fn holds_y(&self, y: f64) -> bool {
        y.is_finite() && (-1e-9..=1.0 + 1e-9).contains(&self.y.place(y))
    }
}

fn picture(out: &mut String, chart: &Chart, width: f64, height: Option<f64>, view: Option<View>) {
    let f = Frame::new(width, height);
    // The axes of the figure itself keep the ticks that the figure chose. Another view gets
    // round numbers of its own, as many as there is room for.
    let view = view.map(|asked| chart.fit(asked)).filter(|view| !chart.is_home(*view));
    let plot_height = f.height - f.top - f.bottom;
    let moved_y = view.map(|view| chart.y.over(view.y, (plot_height / 56.0) as usize));
    let y = moved_y.as_ref().unwrap_or(&chart.y);
    // The numbers of the vertical axis stand to the left of the plot, which leaves them room.
    let longest = y.ticks.iter().map(|&value| tick(value).len()).max().unwrap_or(0);
    let left = (12.0 + (6.7 * longest as f64).ceil()).max(38.0);
    let plot_width = f.width - left - f.right;
    let moved_x = view.map(|view| chart.x.over(view.x, (plot_width / 90.0) as usize));
    let x = moved_x.as_ref().unwrap_or(&chart.x);
    let plot = Plot {
        x,
        y,
        width: plot_width,
        height: plot_height,
    };
    let (pw, ph) = (plot.width, plot.height);

    let _ = write!(
        out,
        "<svg class=\"fig\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"img\" tabindex=\"0\" aria-label=\"{alt}\" data-hover=\"{hover}\">",
        w = f.width,
        h = f.height,
        alt = esc(&chart.alt),
        hover = esc(&hover(chart, &plot, (left, f.top), view.is_some())),
    );

    // The grid and the numbers along the axes.
    out.push_str("<g class=\"fig-grid\">");
    for &value in &y.ticks {
        if value > y.min {
            let at = px(f.top + plot.at_y(value));
            let _ = write!(out, "<line x1=\"{}\" y1=\"{at}\" x2=\"{}\" y2=\"{at}\"/>", px(left), px(left + pw));
        }
    }
    out.push_str("</g><g class=\"fig-ticks\">");
    for &value in &y.ticks {
        let _ = write!(
            out,
            "<text x=\"{}\" y=\"{}\" text-anchor=\"end\">{}</text>",
            px(left - 8.0),
            px(f.top + plot.at_y(value) + 4.0),
            tick(value)
        );
    }
    for &value in &x.ticks {
        let _ = write!(
            out,
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
            px(left + plot.at_x(value)),
            px(f.top + ph + 18.0),
            tick(value)
        );
    }
    out.push_str("</g>");

    // The data, in nested pictures that cut off what leaves the plot: curves and areas at the
    // plot itself, give or take the width of a line, and dots a little farther out at the
    // sides and below, so that a dot on the edge is drawn whole.
    let _ = write!(
        out,
        "<svg class=\"fig-plot\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"><svg x=\"{}\" width=\"{}\" height=\"{}\"><g transform=\"translate(1 0)\">",
        px(left - EDGE),
        px(f.top),
        px(pw + 2.0 * EDGE),
        px(ph + EDGE),
        EDGE - 1.0,
        px(pw + 2.0),
        px(ph + 1.5)
    );
    curves(out, chart, &plot);
    let _ = write!(out, "</g></svg><g transform=\"translate({EDGE} 0)\">");
    dots(out, chart, &plot, 4.0);
    out.push_str("</g></svg>");

    // The axis, and the words: what the axes measure, what the reference lines are, and the
    // names written on the data. A word is written only where its place is in view.
    let _ = write!(
        out,
        "<line class=\"fig-axis\" x1=\"{}\" y1=\"{at}\" x2=\"{}\" y2=\"{at}\"/>",
        px(left),
        px(left + pw),
        at = px(f.top + ph)
    );
    let _ = write!(
        out,
        "<text class=\"fig-axis-title\" x=\"0\" y=\"13\">{}</text>",
        marked(&y.title, "<tspan class=\"var\">", "</tspan>")
    );
    let _ = write!(
        out,
        "<text class=\"fig-axis-title\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
        px(left + pw / 2.0),
        px(f.top + ph + 40.0),
        marked(&x.title, "<tspan class=\"var\">", "</tspan>")
    );
    for rule in chart.rules.iter().filter(|rule| !rule.label.is_empty()) {
        let label = marked(&rule.label, "<tspan class=\"var\">", "</tspan>");
        if rule.vertical && plot.holds_x(rule.at) {
            let _ = write!(
                out,
                "<text class=\"fig-rule-label\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{label}</text>",
                px(left + plot.at_x(rule.at)),
                px(f.top - 8.0)
            );
        } else if !rule.vertical && plot.holds_y(rule.at) {
            let _ = write!(
                out,
                "<text class=\"fig-rule-label fig-halo\" x=\"{}\" y=\"{}\">{label}</text>",
                px(left + 6.0),
                px(f.top + plot.at_y(rule.at) - 6.0)
            );
        }
    }
    // A name is written on the data only where the picture is wide enough to hold it. The
    // legend has every name at any width.
    let labels = chart.series.iter().filter_map(|series| series.label.as_ref());
    for label in labels.filter(|label| f.width >= LABELLED && plot.holds_x(label.x) && plot.holds_y(label.y)) {
        let _ = write!(
            out,
            "<text class=\"fig-label\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
            px(left + plot.at_x(label.x)),
            px(f.top + plot.at_y(label.y) + 4.0),
            marked(&label.text, "<tspan class=\"var\">", "</tspan>")
        );
    }
    out.push_str("</svg>");
}

/// The data that runs across the plot: areas, reference lines and curves.
fn curves(out: &mut String, chart: &Chart, plot: &Plot) {
    for series in chart.series.iter().filter(|s| s.mark == Mark::Area) {
        for (range, piece) in pieces(&series.curve) {
            let mut d = path(piece, plot);
            for (i, &(x, _)) in piece.iter().enumerate().rev() {
                let base = series.base.get(range.start + i).copied().unwrap_or(plot.y.min);
                let _ = write!(d, "L{} {}", px(plot.at_x(x)), px(plot.at_y(base)));
            }
            let _ = write!(out, "<path class=\"fig-area s{}\" d=\"{d}Z\"/>", series.slot);
            if !series.base.is_empty() {
                // Where one area lies on another, a gap in the colour of the page parts them.
                let mut edge = String::new();
                for (i, &(x, _)) in piece.iter().enumerate() {
                    let command = if i == 0 { 'M' } else { 'L' };
                    let _ = write!(
                        edge,
                        "{command}{} {}",
                        px(plot.at_x(x)),
                        px(plot.at_y(series.base[range.start + i]))
                    );
                }
                let _ = write!(out, "<path class=\"fig-gap\" d=\"{edge}\"/>");
            }
        }
    }
    for rule in &chart.rules {
        let (x1, y1, x2, y2) = if rule.vertical {
            (plot.at_x(rule.at), 0.0, plot.at_x(rule.at), plot.height)
        } else {
            (0.0, plot.at_y(rule.at), plot.width, plot.at_y(rule.at))
        };
        let _ = write!(
            out,
            "<line class=\"fig-rule\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
            px(x1),
            px(y1),
            px(x2),
            px(y2)
        );
    }
    for series in chart.series.iter().filter(|s| s.mark == Mark::Line) {
        let d: String = pieces(&series.curve).map(|(_, piece)| path(piece, plot)).collect();
        let _ = write!(out, "<path class=\"fig-line s{}\" d=\"{d}\"/>", series.slot);
    }
}

/// The data that stands at single places: a dot for each value that is in view.
fn dots(out: &mut String, chart: &Chart, plot: &Plot, radius: f64) {
    for series in chart.series.iter().filter(|s| s.mark == Mark::Dots) {
        let _ = write!(out, "<g class=\"fig-dots s{}\">", series.slot);
        for (column, value) in chart.columns.iter().zip(&series.values) {
            if let Some(value) = value.filter(|&v| plot.holds_x(column.x) && plot.holds_y(v)) {
                let _ = write!(
                    out,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{radius}\"/>",
                    px(plot.at_x(column.x)),
                    px(plot.at_y(value))
                );
            }
        }
        out.push_str("</g>");
    }
}

/// The data alone, without words, in a picture of the given size: what stands for the figure
/// where a page links to it.
pub fn still(chart: &Chart, width: f64, height: f64) -> String {
    let pad = 6.0;
    let plot = Plot {
        x: &chart.x,
        y: &chart.y,
        width: width - 2.0 * pad,
        height: height - 2.0 * pad,
    };
    let (pw, ph) = (plot.width, plot.height);
    let mut out = format!(
        "<svg class=\"fig fig-thumb\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" aria-hidden=\"true\"><svg class=\"fig-plot\" x=\"{pad}\" y=\"{pad}\" width=\"{pw}\" height=\"{ph}\">"
    );
    curves(&mut out, chart, &plot);
    dots(&mut out, chart, &plot, 1.5 * width / 168.0);
    let _ = write!(
        out,
        "</svg><line class=\"fig-axis\" x1=\"{pad}\" y1=\"{at}\" x2=\"{}\" y2=\"{at}\"/></svg>",
        pad + pw,
        at = pad + ph
    );
    out
}

/// The small picture of a figure.
pub fn thumbnail(chart: &Chart) -> String {
    still(chart, 168.0, 96.0)
}

/// The pieces of a curve between the points that are not numbers, each with the range of
/// indices it covers.
fn pieces(curve: &[(f64, f64)]) -> impl Iterator<Item = (std::ops::Range<usize>, &[(f64, f64)])> {
    let mut start = 0;
    let mut ranges = Vec::new();
    for (i, &(x, y)) in curve.iter().enumerate() {
        if x.is_nan() || y.is_nan() {
            if i > start {
                ranges.push(start..i);
            }
            start = i + 1;
        }
    }
    if curve.len() > start {
        ranges.push(start..curve.len());
    }
    ranges.into_iter().map(move |range| (range.clone(), &curve[range]))
}

fn path(piece: &[(f64, f64)], plot: &Plot) -> String {
    let mut d = String::new();
    for (i, &(x, y)) in piece.iter().enumerate() {
        let command = if i == 0 { 'M' } else { 'L' };
        let _ = write!(d, "{command}{} {}", px(plot.at_x(x)), px(plot.at_y(y)));
    }
    d
}

/// The ends of an axis as the script needs them: what is shown, what the figure shows itself
/// and how far the reader can go.
fn ends(out: &mut String, name: &str, shown: &Axis, home: &Axis, reach: (f64, f64)) {
    let _ = write!(
        out,
        "\"{name}\":{{\"log\":{},\"at\":[{},{}],\"home\":[{},{}],\"reach\":[{},{}]}},",
        shown.scale == Scale::Log,
        shown.min,
        shown.max,
        home.min,
        home.max,
        reach.0,
        reach.1
    );
}

/// What the site's script needs to answer the pointer: where the plot is and what part of
/// the plane it shows, which series there are, and at each column in view where each value
/// sits and how it is written.
fn hover(chart: &Chart, plot: &Plot, (left, top): (f64, f64), moved: bool) -> String {
    let mut out = String::new();
    let _ = write!(out, "{{\"plot\":[{},{},{},{}],", px(left), px(top), px(plot.width), px(plot.height));
    let reach = chart.reach();
    ends(&mut out, "x", plot.x, &chart.x, reach.x);
    ends(&mut out, "y", plot.y, &chart.y, reach.y);
    let _ = write!(out, "\"moved\":{moved},\"series\":[");
    for (i, series) in chart.series.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"name\":");
        json_text(&mut out, &plain(&series.name));
        let mark = match series.mark {
            Mark::Line => "line",
            Mark::Dots => "dot",
            Mark::Area => "area",
        };
        let _ = write!(out, ",\"slot\":{},\"mark\":\"{mark}\"}}", series.slot);
    }
    out.push_str("],\"rows\":[");
    let mut first = true;
    for (c, column) in chart.columns.iter().enumerate().filter(|(_, column)| plot.holds_x(column.x)) {
        if !first {
            out.push(',');
        }
        first = false;
        let _ = write!(out, "{{\"x\":{},\"label\":", px(left + plot.at_x(column.x)));
        let heading: Vec<String> = chart
            .lead
            .iter()
            .zip(&column.cells)
            .map(|(name, cell)| format!("{} = {cell}", plain(name)))
            .collect();
        json_text(&mut out, &heading.join(", "));
        out.push_str(",\"values\":[");
        for (s, series) in chart.series.iter().enumerate() {
            if s > 0 {
                out.push(',');
            }
            match series.values.get(c).copied().flatten() {
                None => out.push_str("null"),
                Some(value) => {
                    out.push('[');
                    if plot.holds_y(value) {
                        out.push_str(&px(top + plot.at_y(value)));
                    } else {
                        out.push_str("null");
                    }
                    out.push(',');
                    json_text(&mut out, &number(value));
                    out.push(']');
                }
            }
        }
        out.push_str("]}");
    }
    out.push_str("]}");
    out
}

fn table(out: &mut String, chart: &Chart) {
    out.push_str(
        "<details class=\"fig-table\"><summary>The numbers in this figure</summary><div class=\"fig-table-scroll\"><table><thead><tr>",
    );
    for name in &chart.lead {
        let _ = write!(out, "<th scope=\"col\">{}</th>", marked(name, "<i>", "</i>"));
    }
    for series in &chart.series {
        let _ = write!(out, "<th scope=\"col\">{}</th>", marked(&series.name, "<i>", "</i>"));
    }
    out.push_str("</tr></thead><tbody>");
    for (c, column) in chart.columns.iter().enumerate() {
        out.push_str("<tr>");
        for cell in &column.cells {
            let _ = write!(out, "<td>{}</td>", esc(cell));
        }
        for series in &chart.series {
            let text = series.values.get(c).copied().flatten().map(number).unwrap_or_default();
            let _ = write!(out, "<td>{text}</td>");
        }
        out.push_str("</tr>");
    }
    out.push_str("</tbody></table></div></details>");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Chart {
        Chart {
            x: Axis {
                title: "Size, *p*".to_string(),
                min: 1.0,
                max: 100.0,
                scale: Scale::Log,
                ticks: vec![1.0, 10.0, 100.0],
            },
            y: Axis {
                title: "Error".to_string(),
                min: 0.0,
                max: 2.0,
                scale: Scale::Linear,
                ticks: vec![0.0, 1.0, 2.0],
            },
            lead: vec!["*p*".to_string()],
            columns: vec![
                Column {
                    x: 1.0,
                    cells: vec!["1".to_string()],
                },
                Column {
                    x: 10.0,
                    cells: vec!["10".to_string()],
                },
            ],
            series: vec![
                Series {
                    name: "Error of <a> & \"b\"".to_string(),
                    slot: 1,
                    mark: Mark::Line,
                    curve: vec![(1.0, 0.5), (5.0, f64::INFINITY), (f64::NAN, f64::NAN), (10.0, 1.0), (100.0, 1.5)],
                    base: Vec::new(),
                    values: vec![Some(0.5), Some(1.0)],
                    label: None,
                },
                Series {
                    name: "Measured".to_string(),
                    slot: 1,
                    mark: Mark::Dots,
                    curve: Vec::new(),
                    base: Vec::new(),
                    values: vec![Some(0.25), Some(7.0)],
                    label: None,
                },
            ],
            rules: vec![Rule {
                at: 10.0,
                vertical: true,
                label: "threshold".to_string(),
            }],
            alt: "An example.".to_string(),
        }
    }

    #[test]
    fn numbers_are_written_for_readers() {
        assert_eq!(number(0.123456), "0.12");
        assert_eq!(number(12.345), "12.3");
        assert_eq!(number(412.7), "413");
        assert_eq!(number(f64::INFINITY), "∞");
        assert_eq!(tick(0.5), "0.5");
        assert_eq!(tick(10.0), "10");
        assert_eq!(tick(0.0), "0");
    }

    #[test]
    fn the_picture_has_every_part_and_escapes_its_text() {
        let html = html(&example(), 720.0, None);
        assert!(html.starts_with("<ul class=\"fig-legend\">"));
        assert!(html.contains("Error of &lt;a&gt; &amp; &quot;b&quot;"));
        assert!(!html.contains("<a>"));
        assert!(html.contains("viewBox=\"0 0 720 403\""));
        assert!(html.contains("<tspan class=\"var\">p</tspan>"));
        assert!(html.contains("<th scope=\"col\"><i>p</i></th>"));
        // The curve is drawn in two pieces, and no coordinate is infinite or not a number.
        let line = html.split("class=\"fig-line s1\" d=\"").nth(1).unwrap().split('"').next().unwrap();
        assert_eq!(line.matches('M').count(), 2);
        assert!(!html.contains("inf") && !html.contains("NaN"));
        // A dot is drawn only where its value is inside the plot; the table has both values.
        assert_eq!(html.matches("<circle").count(), 1);
        assert!(html.contains("<td>0.25</td>") && html.contains("<td>7.00</td>"));
    }

    #[test]
    fn the_readout_data_is_valid_and_complete() {
        let html = html(&example(), 500.0, None);
        let data = html.split("data-hover=\"").nth(1).unwrap().split('"').next().unwrap();
        let data = data
            .replace("&quot;", "\"")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&");
        assert!(
            data.starts_with(
                "{\"plot\":[38,46,448,186],\"x\":{\"log\":true,\"at\":[1,100],\"home\":[1,100],\"reach\":[1,100]},\"y\":{\"log\":false,\"at\":[0,2],\"home\":[0,2],\"reach\":[0,7.28"
            ),
            "{data}"
        );
        assert!(data.contains("\"moved\":false,\"series\":[{\"name\":\"Error of <a> & \\\"b\\\"\""));
        assert!(data.contains("\"label\":\"p = 10\""));
        // The value outside the plot has no position but keeps its text.
        assert!(data.contains("[null,\"7.00\"]"));
        assert_eq!(data.matches('{').count(), data.matches('}').count());
        assert_eq!(data.matches('[').count(), data.matches(']').count());
    }

    #[test]
    fn the_width_is_kept_within_bounds() {
        assert!(html(&example(), 10.0, None).contains("viewBox=\"0 0 320 280\""));
        assert!(html(&example(), 5000.0, None).contains("viewBox=\"0 0 1800 440\""));
        assert!(html(&example(), f64::NAN, None).contains("viewBox=\"0 0 720 403\""));
        // On a page of its own the picture is given its height.
        assert!(html(&example(), 1200.0, Some(700.0)).contains("viewBox=\"0 0 1200 700\""));
        assert!(html(&example(), 1200.0, Some(9.0)).contains("viewBox=\"0 0 1200 240\""));
        assert!(html(&example(), 1200.0, Some(f64::NAN)).contains("viewBox=\"0 0 1200 440\""));
        // The small picture has the data and no words.
        let small = thumbnail(&example());
        assert!(small.starts_with("<svg class=\"fig fig-thumb\" viewBox=\"0 0 168 96\""));
        assert!(small.contains("class=\"fig-line") && !small.contains("<text") && !small.contains("data-hover"));
        assert_eq!(small.matches("<svg").count(), small.matches("</svg>").count());
    }

    #[test]
    fn round_numbers_are_found_for_any_stretch() {
        assert_eq!(ticks(Scale::Linear, 0.0, 2.0, 4), [0.0, 0.5, 1.0, 1.5, 2.0]);
        assert_eq!(ticks(Scale::Linear, -0.3, 0.3, 3), [-0.2, 0.0, 0.2]);
        let close: Vec<String> = ticks(Scale::Linear, 1.2341, 1.2349, 4).into_iter().map(tick).collect();
        assert_eq!(close, ["1.2342", "1.2344", "1.2346", "1.2348"]);
        // On a logarithmic axis: 1, 2 and 5 in every decade, the powers of ten when those are
        // too many, and even steps within a decade.
        assert_eq!(ticks(Scale::Log, 0.2, 5.0, 6), [0.2, 0.5, 1.0, 2.0, 5.0]);
        assert_eq!(ticks(Scale::Log, 1.0, 100.0, 5), [1.0, 10.0, 100.0]);
        assert_eq!(ticks(Scale::Log, 1e-8, 1.0, 4), [1e-8, 1e-5, 1e-2]);
        let within: Vec<String> = ticks(Scale::Log, 2.0, 3.0, 5).into_iter().map(tick).collect();
        assert_eq!(within, ["2", "2.2", "2.4", "2.6", "2.8", "3"]);
        for (min, max) in [(0.2, 5.0), (0.93, 1.07), (3.0, 4.0), (1e-3, 2e-3), (40.0, 41.0)] {
            for most in 2..12 {
                let found = ticks(Scale::Log, min, max, most);
                assert!(found.len() >= 2, "{min} to {max} with {most}: {found:?}");
                assert!(found.iter().all(|&value| value >= min * 0.999 && value <= max * 1.001));
                assert!(found.windows(2).all(|pair| pair[0] < pair[1]));
            }
        }
    }

    #[test]
    fn a_view_stays_within_reach_and_is_never_too_close() {
        let chart = example();
        // The figure shows 0 to 2; a dot at 7 lies above, and the view can go up to it.
        let reach = chart.reach();
        assert_eq!(reach.x, (1.0, 100.0));
        assert_eq!(reach.y.0, 0.0);
        assert!((reach.y.1 - 7.28).abs() < 1e-9);
        let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
        let asked = View {
            x: (5.0, 50.0),
            y: (0.4, 1.2),
        };
        let fit = chart.fit(asked);
        assert!(near(fit.x, asked.x) && near(fit.y, asked.y), "{fit:?}");
        // Too far out: as far as the data goes. Off to one side: moved back, with its length kept.
        let far = chart.fit(View {
            x: (0.001, 1e6),
            y: (-50.0, 50.0),
        });
        assert!(near(far.x, reach.x) && near(far.y, reach.y), "{far:?}");
        let aside = chart.fit(View {
            x: (1.0, 100.0),
            y: (6.5, 8.5),
        });
        assert!(near(aside.y, (5.28, 7.28)), "{aside:?}");
        // Too close: a thousandth of the axis, around the same middle.
        let close = chart.fit(View {
            x: (1.0, 100.0),
            y: (1.0, 1.0 + 1e-9),
        });
        assert!((close.y.1 - close.y.0 - 0.002).abs() < 1e-9 && (close.y.0 + close.y.1 - 2.0).abs() < 1e-6);
        // What is not a stretch of the axis gives the axis.
        for bad in [(f64::NAN, 1.0), (0.0, 5.0), (-1.0, 5.0), (3.0, 3.0)] {
            assert_eq!(chart.fit(View { x: bad, y: (0.0, 2.0) }).x, (1.0, 100.0), "{bad:?}");
        }
        assert!(chart.is_home(chart.fit(chart.home())));
    }

    #[test]
    fn another_view_is_drawn_with_numbers_of_its_own() {
        let chart = example();
        let home = draw(&chart, 720.0, None, None).picture;
        assert_eq!(draw(&chart, 720.0, None, Some(chart.home())).picture, home);

        let view = View {
            x: (5.0, 50.0),
            y: (0.4, 1.2),
        };
        let moved = draw(&chart, 720.0, None, Some(view)).picture;
        assert!(moved.contains("viewBox=\"0 0 720 403\""));
        assert!(moved.contains("&quot;moved&quot;:true") && home.contains("&quot;moved&quot;:false"));
        // Round numbers for this stretch, and only the column that is in view.
        for number in ["0.4", "0.6", "0.8", "1.2", "5", "10", "20", "50"] {
            assert!(moved.contains(&format!(">{number}</text>")), "{number}");
        }
        assert!(!moved.contains(">100</text>"));
        assert!(moved.contains("p = 10") && !moved.contains("p = 1&quot;"));
        assert!(moved.contains(">threshold</text>"));
        assert!(!moved.contains("inf") && !moved.contains("NaN"));
        // A reference line that is out of view is not named.
        let beside = View {
            x: (20.0, 80.0),
            y: (0.4, 1.2),
        };
        assert!(!draw(&chart, 720.0, None, Some(beside)).picture.contains("threshold"));
        // Long numbers on the vertical axis get the room they need.
        let close = View {
            x: (5.0, 50.0),
            y: (1.2341, 1.2349),
        };
        let picture = draw(&chart, 720.0, None, Some(close)).picture;
        assert!(picture.contains(">1.2345</text>"), "{picture}");
        assert!(picture.contains("{&quot;plot&quot;:[53,46,653,309]"), "{}", &picture[..400]);
    }
}
