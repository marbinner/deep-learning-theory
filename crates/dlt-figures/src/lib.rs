//! The interactive figures of the wiki.
//!
//! A figure computes its own data and draws itself as an HTML fragment: a legend, a picture
//! and a table of the same numbers. The same code runs twice. When the site is built it gives
//! every page a finished figure, which needs no script. In the reader's browser, compiled to
//! WebAssembly, it draws the figure again whenever a control is moved.
//!
//! To add a figure, write a module with a `static FIGURE` and list it in `FIGURES`.

pub mod chart;
mod diagram;
pub mod edge_of_stability;
pub mod formula;
pub mod least_squares;
pub mod linalg;
mod max_margin;
mod output_distribution;
mod random_features;
pub mod rng;
mod shared_filter;
mod spectral_bias;
mod tangent_kernel;

use std::cell::RefCell;
use std::fmt::Write as _;

use chart::{Chart, Drawing, View, esc, marked};

/// What a control lets the reader choose.
pub enum Kind {
    /// Any number from `min` to `max`, in steps of `step`.
    Range { min: f64, max: f64, step: f64 },
    /// One of a few named values.
    Steps(&'static [(&'static str, f64)]),
}

pub struct Control {
    pub name: &'static str,
    /// In it, `*p*` marks a variable, which is set in italics.
    pub label: &'static str,
    pub kind: Kind,
    /// Where the control stands when the page is built. For steps, the position in the list.
    pub default: f64,
}

impl Control {
    /// The value that a position of the control stands for, or what is wrong with the position.
    fn value(&self, position: f64) -> Result<f64, String> {
        if !position.is_finite() {
            return Err(format!("`{}` is not a number", self.name));
        }
        Ok(match self.kind {
            Kind::Range { min, max, .. } => position.clamp(min, max),
            Kind::Steps(steps) => steps[(position.round().max(0.0) as usize).min(steps.len() - 1)].1,
        })
    }
}

pub struct Figure {
    /// The name by which a note asks for the figure, in lower-case-with-hyphens.
    pub id: &'static str,
    /// What is plotted. `*p*` sets a variable in italics.
    pub title: &'static str,
    /// What is computed and how, in enough detail to repeat it. The figure's page shows it.
    pub about: &'static str,
    /// The file that holds the figure, from the root of the repository.
    pub file: &'static str,
    pub controls: &'static [Control],
    /// Whether the figure shows a random sample, which the reader can draw again.
    pub sampled: bool,
    /// The data of the figure, from the values of the controls and the seed alone: the size
    /// of the picture and the part of it that is shown are the business of the drawing.
    build: Build,
}

/// How a figure computes its data: by the code of its module, or from the formulas of a block
/// in a note (see `formula`). A diagram, which a block with a `frame` defines, has no data: it
/// is a few shapes in a plane (see `diagram`).
pub(crate) enum Build {
    Code(fn(&Args) -> Chart),
    Formula(&'static formula::Formula),
    Diagram(&'static diagram::Diagram),
}

/// What a figure is drawn for.
pub struct Args {
    /// The value of each control, in the order of `Figure::controls`.
    pub values: Vec<f64>,
    /// Which random sample to draw.
    pub seed: u64,
    /// The width of the picture in pixels.
    pub width: f64,
    /// Its height, where the page gives the figure a space to fill.
    pub height: Option<f64>,
    /// The part of the plane to show, once the reader has moved away from what the figure
    /// shows itself.
    pub view: Option<View>,
}

/// The names under which a request gives the ends of the view: the horizontal axis from `x0`
/// to `x1` and the vertical axis from `y0` to `y1`.
pub const VIEW: [&str; 4] = ["x0", "x1", "y0", "y1"];

/// The width for which a figure is drawn when the site is built.
pub const WIDTH: f64 = 720.0;

static FIGURES: [&Figure; 8] = [
    &least_squares::FIGURE,
    &random_features::FIGURE,
    &tangent_kernel::FIGURE,
    &output_distribution::FIGURE,
    &max_margin::FIGURE,
    &spectral_bias::FIGURE,
    &edge_of_stability::FIGURE,
    &shared_filter::FIGURE,
];

/// Every figure: the modules of this crate, then the figures that blocks in notes define.
pub fn all() -> Vec<&'static Figure> {
    FIGURES.iter().copied().chain(formula::defined()).collect()
}

pub fn find(id: &str) -> Option<&'static Figure> {
    built_in(id).or_else(|| formula::defined().into_iter().find(|figure| figure.id == id))
}

/// The figure of this crate with that name, if there is one.
pub fn built_in(id: &str) -> Option<&'static Figure> {
    FIGURES.iter().copied().find(|figure| figure.id == id)
}

impl Figure {
    /// The figure as the page is built: every control at its default.
    pub fn defaults(&self) -> Args {
        self.args(&[]).expect("the defaults of a figure are valid")
    }

    /// The figure for the given positions of its controls, `seed`, `width`, `height` and the
    /// four ends of the view. What is not given keeps its default; a name that the figure
    /// does not have is an error.
    pub fn args(&self, given: &[(&str, &str)]) -> Result<Args, String> {
        let mut positions: Vec<f64> = self.controls.iter().map(|control| control.default).collect();
        let (mut seed, mut width, mut height) = (0, WIDTH, None);
        let mut ends = [None; 4];
        for &(name, text) in given {
            let number = || {
                text.trim()
                    .parse::<f64>()
                    .map_err(|_| format!("`{name}` is not a number: `{text}`"))
            };
            if name == "seed" {
                seed = number()?.clamp(0.0, 1e9) as u64;
            } else if name == "width" {
                width = number()?;
            } else if name == "height" {
                height = Some(number()?);
            } else if let Some(i) = VIEW.iter().position(|end| *end == name) {
                ends[i] = Some(number()?);
            } else if let Some(i) = self.controls.iter().position(|control| control.name == name) {
                positions[i] = number()?;
            } else {
                return Err(format!("the figure `{}` has no control `{name}`", self.id));
            }
        }
        let values = self
            .controls
            .iter()
            .zip(positions)
            .map(|(control, position)| control.value(position))
            .collect::<Result<_, _>>()?;
        let view = match ends {
            [Some(x0), Some(x1), Some(y0), Some(y1)] => Some(View { x: (x0, x1), y: (y0, y1) }),
            _ => None,
        };
        Ok(Args {
            values,
            seed,
            width,
            height,
            view,
        })
    }

    /// The parts of the figure that change with its controls and with the view: the legend,
    /// the picture and the table.
    pub fn drawing(&self, args: &Args) -> Drawing {
        match (self.build_diagram(), self.chart(args)) {
            (Some(diagram), _) => diagram.drawing(args.width, args.height),
            (None, Some(chart)) => chart::draw(&chart, args.width, args.height, args.view),
            (None, None) => unreachable!("a figure is a chart or a diagram"),
        }
    }

    /// The data of the figure for these values of its controls. A diagram has none.
    pub fn chart(&self, args: &Args) -> Option<Chart> {
        match self.build {
            Build::Code(build) => Some(build(args)),
            Build::Formula(formula) => Some(formula.chart(self.title, &args.values)),
            Build::Diagram(_) => None,
        }
    }

    fn build_diagram(&self) -> Option<&'static diagram::Diagram> {
        match self.build {
            Build::Diagram(diagram) => Some(diagram),
            _ => None,
        }
    }

    /// Whether the figure is written in a block of a note, and not as a module of this crate.
    pub fn is_written_in_a_note(&self) -> bool {
        matches!(self.build, Build::Formula(_) | Build::Diagram(_))
    }

    /// Whether the figure is a diagram: shapes in a plane, with no axes and no data.
    pub fn is_diagram(&self) -> bool {
        matches!(self.build, Build::Diagram(_))
    }

    /// The same as one fragment.
    pub fn body(&self, args: &Args) -> String {
        let drawing = self.drawing(args);
        drawing.legend + &drawing.picture + &drawing.table
    }

    /// What kind of figure it is, as a page names it.
    pub fn kind(&self) -> &'static str {
        if self.is_diagram() {
            "Diagram"
        } else if self.controls.is_empty() && !self.sampled {
            "Figure"
        } else {
            "Interactive figure"
        }
    }

    /// The title with its variables in italics.
    pub fn title_html(&self) -> String {
        marked(self.title, "<i>", "</i>")
    }

    /// What is computed, with its variables in italics.
    pub fn about_html(&self) -> String {
        marked(self.about, "<i>", "</i>")
    }

    /// The title and what is computed as plain text, for an index.
    pub fn title_text(&self) -> String {
        marked(self.title, "", "")
    }

    pub fn about_text(&self) -> String {
        marked(self.about, "", "")
    }

    /// The data alone, small: what a link to the figure shows of it.
    pub fn thumbnail(&self) -> String {
        self.still(168.0, 96.0)
    }

    /// The data alone in a picture of the given size, for a page that the figure stands for.
    pub fn still(&self, width: f64, height: f64) -> String {
        match (self.build_diagram(), self.chart(&self.defaults())) {
            (Some(diagram), _) => diagram.still(width, height),
            (None, Some(chart)) => chart::still(&chart, width, height),
            (None, None) => unreachable!("a figure is a chart or a diagram"),
        }
    }

    /// The figure as a page shows it among its text: a small picture, the title and `words`,
    /// which is HTML. The picture and the title open the figure's own page, at `href`.
    /// Without `picture` the small picture is left out, for a pass that only reads the page.
    pub fn card(&self, href: &str, words: &str, picture: bool) -> String {
        let href = esc(href);
        format!(
            "<figure class=\"widget\" data-widget=\"{id}\"><a class=\"widget-thumb\" href=\"{href}\" tabindex=\"-1\" aria-hidden=\"true\">{small}</a><div class=\"widget-words\"><p class=\"widget-head\"><span class=\"fig-kind\">{kind}</span> <a class=\"fig-title\" href=\"{href}\">{title}</a></p><figcaption>{words}</figcaption></div></figure>",
            id = self.id,
            small = if picture { self.thumbnail() } else { String::new() },
            kind = self.kind(),
            title = self.title_html(),
        )
    }

    /// The controls of the figure. They are hidden; the site's script shows them once it can
    /// redraw the figure. A control with a few steps offers them side by side, and one with
    /// a range is a slider.
    pub fn controls_html(&self) -> String {
        if self.controls.is_empty() && !self.sampled {
            return String::new();
        }
        let mut out = String::from("<form class=\"fig-controls\" hidden>");
        for control in self.controls {
            let label = marked(control.label, "<i>", "</i>");
            let name = control.name;
            match control.kind {
                Kind::Range { min, max, step } => {
                    let _ = write!(
                        out,
                        "<label class=\"fig-control\"><span>{label}</span><input type=\"range\" name=\"{name}\" min=\"{min}\" max=\"{max}\" step=\"{step}\" value=\"{value}\"><output>{value}</output></label>",
                        value = control.default
                    );
                }
                Kind::Steps(steps) => {
                    let chosen = (control.default as usize).min(steps.len() - 1);
                    let _ = write!(out, "<fieldset class=\"fig-control fig-steps\"><legend>{label}</legend>");
                    for (position, step) in steps.iter().enumerate() {
                        let _ = write!(
                            out,
                            "<label><input type=\"radio\" name=\"{name}\" value=\"{position}\"{}><span>{}</span></label>",
                            if position == chosen { " checked" } else { "" },
                            esc(step.0)
                        );
                    }
                    out.push_str("</fieldset>");
                }
            }
        }
        if self.sampled {
            out.push_str("<button type=\"button\" class=\"fig-resample\">Draw a new sample</button>");
        }
        out.push_str("</form>");
        out
    }
}

thread_local! {
    /// The data of the figure that was drawn last, with what it was computed for. A reader who
    /// moves the view, or whose window changes its size, is shown the same data again, and the
    /// data is not computed again for that.
    static LAST: RefCell<Option<(String, Chart)>> = const { RefCell::new(None) };
}

/// Answers a request from the page: the name of a figure on the first line, then one
/// `name=value` on each line. The answer is the body of the figure, or with `part=picture`
/// the picture alone.
pub fn respond(request: &str) -> Result<String, String> {
    let mut lines = request.lines();
    let id = lines.next().unwrap_or("").trim();
    let figure = find(id).ok_or_else(|| format!("there is no figure `{id}`"))?;
    let mut part = "all";
    let mut given = Vec::new();
    for line in lines.filter(|line| !line.trim().is_empty()) {
        let (name, value) = line
            .split_once('=')
            .ok_or_else(|| format!("expected `name=value`, found `{line}`"))?;
        if name == "part" {
            part = value.trim();
        } else {
            given.push((name, value));
        }
    }
    let args = figure.args(&given)?;
    if let Some(diagram) = figure.build_diagram() {
        let drawing = diagram.drawing(args.width, args.height);
        return match part {
            "all" => Ok(drawing.legend + &drawing.picture + &drawing.table),
            "picture" => Ok(drawing.picture),
            other => Err(format!("a figure has no part `{other}`")),
        };
    }
    let key = format!("{id} {:?} {}", args.values, args.seed);
    LAST.with(|last| {
        let mut last = last.borrow_mut();
        if !matches!(&*last, Some((computed, _)) if *computed == key) {
            *last = Some((key, figure.chart(&args).expect("a figure that is not a diagram has data")));
        }
        let chart = &last.as_ref().expect("the data was just computed").1;
        let drawing = chart::draw(chart, args.width, args.height, args.view);
        match part {
            "all" => Ok(drawing.legend + &drawing.picture + &drawing.table),
            "picture" => Ok(drawing.picture),
            other => Err(format!("a figure has no part `{other}`")),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_figure_is_well_formed() {
        for (i, figure) in FIGURES.iter().enumerate() {
            let id = figure.id;
            assert!(
                !id.is_empty() && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{id}"
            );
            assert!(FIGURES[..i].iter().all(|other| other.id != id), "{id} is listed twice");
            for control in figure.controls {
                let reserved = ["seed", "width", "height", "part"];
                assert!(
                    !reserved.contains(&control.name) && !VIEW.contains(&control.name),
                    "{id}: {} is reserved",
                    control.name
                );
                match control.kind {
                    Kind::Range { min, max, step } => {
                        assert!(
                            min < max && step > 0.0 && (min..=max).contains(&control.default),
                            "{id}: {}",
                            control.name
                        )
                    }
                    Kind::Steps(steps) => assert!((control.default as usize) < steps.len(), "{id}: {}", control.name),
                }
            }
            assert_eq!(figure.kind(), "Interactive figure", "{id}");
            assert!(!figure.title_html().contains('*') && figure.about.len() > 120, "{id}");
            assert!(
                figure.file.starts_with("crates/dlt-figures/src/") && figure.file.ends_with(".rs"),
                "{id}"
            );
            let controls = figure.controls_html();
            assert!(controls.starts_with("<form class=\"fig-controls\" hidden>"), "{id}");
            assert_eq!(controls.contains("fig-resample"), figure.sampled, "{id}");
            assert_eq!(controls.matches(" checked>").count(), controls.matches("<fieldset").count(), "{id}");
            let thumbnail = figure.thumbnail();
            assert!(thumbnail.contains("fig-thumb") && !thumbnail.contains("NaN"), "{id}");
            let card = figure.card("../a&b/", "<em>words</em>", true);
            assert!(card.starts_with(&format!("<figure class=\"widget\" data-widget=\"{id}\">")), "{id}");
            assert_eq!(card.matches("href=\"../a&amp;b/\"").count(), 2, "{id}");
            assert!(
                card.contains("<figcaption><em>words</em></figcaption>") && card.contains(&thumbnail),
                "{id}"
            );
            assert!(!figure.card("x/", "", false).contains("<svg"), "{id}");
            assert!(!figure.title_text().contains('*') && !figure.about_text().contains('*'), "{id}");
            let frame = figure.body(&figure.defaults());
            assert!(frame.contains("<svg class=\"fig\"") && frame.contains("<table>"), "{id}");
            // No number that has no value: `NaN` or `inf` as a word of its own, not inside one.
            let words = || frame.split(|c: char| !c.is_ascii_alphanumeric());
            assert!(words().all(|word| word != "NaN" && word != "inf"), "{id}");
            assert_eq!(frame.matches("<svg").count(), frame.matches("</svg>").count(), "{id}");
        }
    }

    #[test]
    fn a_request_is_answered_or_refused_with_a_reason() {
        let figure = all()[0];
        let body = respond(figure.id).unwrap();
        assert_eq!(body, figure.body(&figure.defaults()));
        assert!(
            respond(&format!("{}\nwidth=400\nseed=3\n", figure.id))
                .unwrap()
                .contains("viewBox=\"0 0 400 ")
        );
        assert!(
            respond(&format!("{}\nwidth=1100\nheight=640\n", figure.id))
                .unwrap()
                .contains("viewBox=\"0 0 1100 640\"")
        );
        assert_eq!(respond("no-such-figure").unwrap_err(), "there is no figure `no-such-figure`");
        assert!(
            respond(&format!("{}\nnonsense=1", figure.id))
                .unwrap_err()
                .contains("has no control `nonsense`")
        );
        assert!(
            respond(&format!("{}\nwidth=wide", figure.id))
                .unwrap_err()
                .contains("is not a number")
        );
        assert!(
            respond(&format!("{}\nwidth", figure.id))
                .unwrap_err()
                .contains("expected `name=value`")
        );
    }

    #[test]
    fn a_control_keeps_its_value_within_its_range() {
        let range = Control {
            name: "a",
            label: "A",
            kind: Kind::Range {
                min: 1.0,
                max: 2.0,
                step: 0.5,
            },
            default: 1.0,
        };
        assert_eq!(range.value(7.0), Ok(2.0));
        assert_eq!(range.value(-7.0), Ok(1.0));
        assert!(range.value(f64::NAN).is_err());
        let steps = Control {
            name: "b",
            label: "B",
            kind: Kind::Steps(&[("ten", 10.0), ("twenty", 20.0)]),
            default: 0.0,
        };
        assert_eq!(steps.value(1.0), Ok(20.0));
        assert_eq!(steps.value(9.0), Ok(20.0));
        assert_eq!(steps.value(-3.0), Ok(10.0));
    }

    #[test]
    fn a_request_can_name_the_view_and_the_part() {
        let figure = all()[0];
        let id = figure.id;
        let whole = respond(&format!("{id}\nwidth=900\nheight=500")).unwrap();
        let picture = respond(&format!("{id}\nwidth=900\nheight=500\npart=picture")).unwrap();
        assert!(picture.starts_with("<svg class=\"fig\"") && picture.ends_with("</svg>"));
        assert!(whole.contains(&picture) && whole.starts_with("<ul class=\"fig-legend\">"));
        assert!(picture.contains("&quot;moved&quot;:false"));
        // All four ends make a view; fewer are no view at all.
        let chart = figure.chart(&figure.defaults()).unwrap();
        let (x, y) = (chart.x.min, chart.y.min);
        let (x1, y1) = ((chart.x.min * chart.x.max).sqrt(), (chart.y.min + chart.y.max) / 2.0);
        let moved = respond(&format!(
            "{id}\nwidth=900\nheight=500\npart=picture\nx0={x}\nx1={x1}\ny0={y}\ny1={y1}"
        ))
        .unwrap();
        assert!(moved.contains("&quot;moved&quot;:true"));
        assert_ne!(moved, picture);
        let some = respond(&format!("{id}\nwidth=900\nheight=500\npart=picture\nx0={x}\nx1={x1}")).unwrap();
        assert_eq!(some, picture);
        // The same request has the same answer, whatever was asked in between.
        assert_eq!(respond(&format!("{id}\nwidth=900\nheight=500\npart=picture")).unwrap(), picture);
        assert_eq!(respond(&format!("{id}\npart=half")).unwrap_err(), "a figure has no part `half`");
    }
}
