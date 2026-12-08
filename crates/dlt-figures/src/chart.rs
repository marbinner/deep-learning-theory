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
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() { "0".to_string() } else { text.to_string() }
}

/// A coordinate in the picture, to a tenth of a pixel.
fn px(value: f64) -> String {
    tick((value * 10.0).round() / 10.0)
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

/// The whole drawing for a space of the given width in pixels. Without a height, the picture
/// has the proportions that suit a column of text.
pub fn html(chart: &Chart, width: f64, height: Option<f64>) -> String {
    let mut out = String::new();
    legend(&mut out, chart);
    picture(&mut out, chart, width, height);
    table(&mut out, chart);
    out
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

/// The frame of the picture: its size and the rectangle that holds the data.
struct Frame {
    width: f64,
    height: f64,
    left: f64,
    top: f64,
    plot_width: f64,
    plot_height: f64,
}

impl Frame {
    fn new(width: f64, height: Option<f64>) -> Frame {
        let width = if width.is_finite() { width } else { 720.0 };
        let width = width.clamp(320.0, 1800.0).round();
        let height = match height.filter(|height| height.is_finite()) {
            Some(height) => height.clamp(240.0, 1200.0).round(),
            None => (width * 0.56).clamp(280.0, 440.0).round(),
        };
        let (left, right, top, bottom) = (38.0, 14.0, 46.0, 48.0);
        Frame {
            width,
            height,
            left,
            top,
            plot_width: width - left - right,
            plot_height: height - top - bottom,
        }
    }
}

fn picture(out: &mut String, chart: &Chart, width: f64, height: Option<f64>) {
    let f = Frame::new(width, height);
    let (pw, ph) = (f.plot_width, f.plot_height);
    // Inside the plot, with the origin at its top left corner. What lies far outside is moved
    // to just outside, so that a curve which diverges does not produce absurd coordinates.
    let at_x = |x: f64| chart.x.place(x) * pw;
    let at_y = |y: f64| ((1.0 - chart.y.place(y)) * ph).clamp(-4.0 * ph, 5.0 * ph);
    let inside = |y: f64| y.is_finite() && (-1e-9..=1.0 + 1e-9).contains(&chart.y.place(y));

    let _ = write!(
        out,
        "<svg class=\"fig\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"img\" tabindex=\"0\" aria-label=\"{alt}\" data-hover=\"{hover}\">",
        w = f.width,
        h = f.height,
        alt = esc(&chart.alt),
        hover = esc(&hover(chart, &f, &at_x, &at_y, &inside)),
    );

    // The grid and the numbers along the axes.
    out.push_str("<g class=\"fig-grid\">");
    for &value in &chart.y.ticks {
        if value > chart.y.min {
            let y = px(f.top + at_y(value));
            let _ = write!(
                out,
                "<line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\"/>",
                px(f.left),
                px(f.left + pw)
            );
        }
    }
    out.push_str("</g><g class=\"fig-ticks\">");
    for &value in &chart.y.ticks {
        let _ = write!(
            out,
            "<text x=\"{}\" y=\"{}\" text-anchor=\"end\">{}</text>",
            px(f.left - 8.0),
            px(f.top + at_y(value) + 4.0),
            tick(value)
        );
    }
    for &value in &chart.x.ticks {
        let _ = write!(
            out,
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
            px(f.left + at_x(value)),
            px(f.top + ph + 18.0),
            tick(value)
        );
    }
    out.push_str("</g>");

    // The data, in a nested picture that cuts off what leaves the plot. It is a little larger
    // than the plot at the sides and below, so that a dot on the edge is drawn whole.
    let _ = write!(
        out,
        "<svg class=\"fig-plot\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"><g transform=\"translate({EDGE} 0)\">",
        px(f.left - EDGE),
        px(f.top),
        px(pw + 2.0 * EDGE),
        px(ph + EDGE)
    );
    marks(out, chart, (pw, ph), &at_x, &at_y, &inside, 4.0);
    out.push_str("</g></svg>");

    // The axis, and the words: what the axes measure, what the reference lines are, and the
    // names written on the data.
    let _ = write!(
        out,
        "<line class=\"fig-axis\" x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\"/>",
        px(f.left),
        px(f.left + pw),
        y = px(f.top + ph)
    );
    let _ = write!(
        out,
        "<text class=\"fig-axis-title\" x=\"0\" y=\"13\">{}</text>",
        marked(&chart.y.title, "<tspan class=\"var\">", "</tspan>")
    );
    let _ = write!(
        out,
        "<text class=\"fig-axis-title\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
        px(f.left + pw / 2.0),
        px(f.top + ph + 40.0),
        marked(&chart.x.title, "<tspan class=\"var\">", "</tspan>")
    );
    for rule in chart.rules.iter().filter(|rule| !rule.label.is_empty()) {
        let label = marked(&rule.label, "<tspan class=\"var\">", "</tspan>");
        if rule.vertical {
            let _ = write!(
                out,
                "<text class=\"fig-rule-label\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{label}</text>",
                px(f.left + at_x(rule.at)),
                px(f.top - 8.0)
            );
        } else {
            let _ = write!(
                out,
                "<text class=\"fig-rule-label fig-halo\" x=\"{}\" y=\"{}\">{label}</text>",
                px(f.left + 6.0),
                px(f.top + at_y(rule.at) - 6.0)
            );
        }
    }
    // A name is written on the data only where the picture is wide enough to hold it. The
    // legend has every name at any width.
    let labels = chart.series.iter().filter_map(|series| series.label.as_ref());
    for label in labels.filter(|_| f.width >= LABELLED) {
        let _ = write!(
            out,
            "<text class=\"fig-label\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
            px(f.left + at_x(label.x)),
            px(f.top + at_y(label.y) + 4.0),
            marked(&label.text, "<tspan class=\"var\">", "</tspan>")
        );
    }
    out.push_str("</svg>");
}

/// The data itself: areas, reference lines, curves and dots, with the origin at the top left
/// corner of a plot that is `pw` wide and `ph` high.
fn marks(
    out: &mut String,
    chart: &Chart,
    (pw, ph): (f64, f64),
    at_x: &dyn Fn(f64) -> f64,
    at_y: &dyn Fn(f64) -> f64,
    inside: &dyn Fn(f64) -> bool,
    radius: f64,
) {
    for series in chart.series.iter().filter(|s| s.mark == Mark::Area) {
        for (range, piece) in pieces(&series.curve) {
            let mut d = path(piece, at_x, at_y);
            for (i, &(x, _)) in piece.iter().enumerate().rev() {
                let base = series.base.get(range.start + i).copied().unwrap_or(chart.y.min);
                let _ = write!(d, "L{} {}", px(at_x(x)), px(at_y(base)));
            }
            let _ = write!(out, "<path class=\"fig-area s{}\" d=\"{d}Z\"/>", series.slot);
            if !series.base.is_empty() {
                // Where one area lies on another, a gap in the colour of the page parts them.
                let mut edge = String::new();
                for (i, &(x, _)) in piece.iter().enumerate() {
                    let command = if i == 0 { 'M' } else { 'L' };
                    let _ = write!(edge, "{command}{} {}", px(at_x(x)), px(at_y(series.base[range.start + i])));
                }
                let _ = write!(out, "<path class=\"fig-gap\" d=\"{edge}\"/>");
            }
        }
    }
    for rule in &chart.rules {
        let (x1, y1, x2, y2) = if rule.vertical {
            (at_x(rule.at), 0.0, at_x(rule.at), ph)
        } else {
            (0.0, at_y(rule.at), pw, at_y(rule.at))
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
        let d: String = pieces(&series.curve).map(|(_, piece)| path(piece, at_x, at_y)).collect();
        let _ = write!(out, "<path class=\"fig-line s{}\" d=\"{d}\"/>", series.slot);
    }
    for series in chart.series.iter().filter(|s| s.mark == Mark::Dots) {
        let _ = write!(out, "<g class=\"fig-dots s{}\">", series.slot);
        for (column, value) in chart.columns.iter().zip(&series.values) {
            if let Some(value) = value.filter(|&v| inside(v)) {
                let _ = write!(
                    out,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{radius}\"/>",
                    px(at_x(column.x)),
                    px(at_y(value))
                );
            }
        }
        out.push_str("</g>");
    }
}

/// The data alone, small and without words: what a link to the figure shows of it.
pub fn thumbnail(chart: &Chart) -> String {
    let (width, height, pad) = (168.0, 96.0, 6.0);
    let (pw, ph) = (width - 2.0 * pad, height - 2.0 * pad);
    let at_x = |x: f64| chart.x.place(x) * pw;
    let at_y = |y: f64| ((1.0 - chart.y.place(y)) * ph).clamp(-4.0 * ph, 5.0 * ph);
    let inside = |y: f64| y.is_finite() && (-1e-9..=1.0 + 1e-9).contains(&chart.y.place(y));
    let mut out = format!(
        "<svg class=\"fig fig-thumb\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" aria-hidden=\"true\"><svg class=\"fig-plot\" x=\"{pad}\" y=\"{pad}\" width=\"{pw}\" height=\"{ph}\">"
    );
    marks(&mut out, chart, (pw, ph), &at_x, &at_y, &inside, 1.5);
    let _ = write!(
        out,
        "</svg><line class=\"fig-axis\" x1=\"{pad}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\"/></svg>",
        pad + pw,
        y = pad + ph
    );
    out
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

fn path(piece: &[(f64, f64)], at_x: &dyn Fn(f64) -> f64, at_y: &dyn Fn(f64) -> f64) -> String {
    let mut d = String::new();
    for (i, &(x, y)) in piece.iter().enumerate() {
        let command = if i == 0 { 'M' } else { 'L' };
        let _ = write!(d, "{command}{} {}", px(at_x(x)), px(at_y(y)));
    }
    d
}

/// What the site's script needs to answer the pointer: where the plot is, which series there
/// are, and at each column where each value sits and how it is written.
fn hover(chart: &Chart, f: &Frame, at_x: &dyn Fn(f64) -> f64, at_y: &dyn Fn(f64) -> f64, inside: &dyn Fn(f64) -> bool) -> String {
    let mut out = String::new();
    let _ = write!(
        out,
        "{{\"plot\":[{},{},{},{}],\"series\":[",
        px(f.left),
        px(f.top),
        px(f.plot_width),
        px(f.plot_height)
    );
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
    for (c, column) in chart.columns.iter().enumerate() {
        if c > 0 {
            out.push(',');
        }
        let _ = write!(out, "{{\"x\":{},\"label\":", px(f.left + at_x(column.x)));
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
                    if inside(value) {
                        out.push_str(&px(f.top + at_y(value)));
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
        assert!(data.starts_with("{\"plot\":[38,46,448,186],\"series\":[{\"name\":\"Error of <a> & \\\"b\\\"\""));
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
}
