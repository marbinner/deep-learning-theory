//! The interactive figures of the wiki.
//!
//! A figure computes its own data and draws itself as an HTML fragment: a legend, a picture
//! and a table of the same numbers. The same code runs twice. When the site is built it gives
//! every page a finished figure, which needs no script. In the reader's browser, compiled to
//! WebAssembly, it draws the figure again whenever a control is moved.
//!
//! To add a figure, write a module with a `static FIGURE` and list it in `FIGURES`.

pub mod chart;
pub mod least_squares;
mod linalg;
mod random_features;
mod rng;

use std::fmt::Write as _;

use chart::{Chart, esc, marked};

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
    pub title: &'static str,
    pub controls: &'static [Control],
    /// Whether the figure shows a random sample, which the reader can draw again.
    pub sampled: bool,
    build: fn(&Args) -> Chart,
}

/// What a figure is drawn for.
pub struct Args {
    /// The value of each control, in the order of `Figure::controls`.
    pub values: Vec<f64>,
    /// Which random sample to draw.
    pub seed: u64,
    /// The width of the picture in pixels.
    pub width: f64,
}

/// The width for which a figure is drawn when the site is built.
pub const WIDTH: f64 = 720.0;

static FIGURES: [&Figure; 2] = [&least_squares::FIGURE, &random_features::FIGURE];

pub fn all() -> &'static [&'static Figure] {
    &FIGURES
}

pub fn find(id: &str) -> Option<&'static Figure> {
    FIGURES.iter().copied().find(|figure| figure.id == id)
}

impl Figure {
    /// The figure as the page is built: every control at its default.
    pub fn defaults(&self) -> Args {
        self.args(&[]).expect("the defaults of a figure are valid")
    }

    /// The figure for the given positions of its controls, `seed` and `width`. What is not
    /// given keeps its default; a name that the figure does not have is an error.
    pub fn args(&self, given: &[(&str, &str)]) -> Result<Args, String> {
        let mut positions: Vec<f64> = self.controls.iter().map(|control| control.default).collect();
        let (mut seed, mut width) = (0, WIDTH);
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
        Ok(Args { values, seed, width })
    }

    /// The part of the figure that changes with its controls: legend, picture and table.
    pub fn body(&self, args: &Args) -> String {
        chart::html(&(self.build)(args), args.width)
    }

    /// The line that a page shows in place of the figure until the reader opens it: what kind
    /// of figure it is, and its title.
    pub fn summary(&self) -> String {
        let kind = if self.controls.is_empty() && !self.sampled {
            "Figure"
        } else {
            "Interactive figure"
        };
        format!(
            "<span class=\"fig-kind\">{kind}</span> <span class=\"fig-title\">{}</span>",
            marked(self.title, "<i>", "</i>")
        )
    }

    /// The figure as a page holds it before any control is moved. The controls are hidden;
    /// the site's script shows them once it can redraw the figure.
    pub fn frame(&self) -> String {
        let mut out = String::new();
        if !self.controls.is_empty() || self.sampled {
            out.push_str("<form class=\"fig-controls\" hidden>");
            for control in self.controls {
                let label = marked(control.label, "<i>", "</i>");
                let name = control.name;
                let _ = write!(out, "<label class=\"fig-control\"><span>{label}</span>");
                match control.kind {
                    Kind::Range { min, max, step } => {
                        let _ = write!(
                            out,
                            "<input type=\"range\" name=\"{name}\" min=\"{min}\" max=\"{max}\" step=\"{step}\" value=\"{value}\"><output>{value}</output>",
                            value = control.default
                        );
                    }
                    Kind::Steps(steps) => {
                        let labels: Vec<&str> = steps.iter().map(|step| step.0).collect();
                        let position = (control.default as usize).min(steps.len() - 1);
                        let _ = write!(
                            out,
                            "<input type=\"range\" name=\"{name}\" min=\"0\" max=\"{}\" step=\"1\" value=\"{position}\" data-labels=\"{}\"><output>{}</output>",
                            steps.len() - 1,
                            esc(&labels.join("|")),
                            esc(labels[position])
                        );
                    }
                }
                out.push_str("</label>");
            }
            if self.sampled {
                out.push_str("<button type=\"button\" class=\"fig-resample\">Draw a new sample</button>");
            }
            out.push_str("</form>");
        }
        let _ = write!(out, "<div class=\"fig-body\">{}</div>", self.body(&self.defaults()));
        out
    }
}

/// Answers a request from the page: the name of a figure on the first line, then one
/// `name=value` on each line. The answer is the body of the figure.
pub fn respond(request: &str) -> Result<String, String> {
    let mut lines = request.lines();
    let id = lines.next().unwrap_or("").trim();
    let figure = find(id).ok_or_else(|| format!("there is no figure `{id}`"))?;
    let given: Vec<(&str, &str)> = lines
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split_once('=').ok_or_else(|| format!("expected `name=value`, found `{line}`")))
        .collect::<Result<_, _>>()?;
    Ok(figure.body(&figure.args(&given)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_figure_is_well_formed() {
        for (i, figure) in all().iter().enumerate() {
            let id = figure.id;
            assert!(
                !id.is_empty() && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{id}"
            );
            assert!(all()[..i].iter().all(|other| other.id != id), "{id} is listed twice");
            for control in figure.controls {
                assert!(!["seed", "width"].contains(&control.name), "{id}: {} is reserved", control.name);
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
            let summary = figure.summary();
            assert!(summary.starts_with("<span class=\"fig-kind\">Interactive figure</span> "), "{id}");
            assert!(!summary.contains('*') && summary.contains("<span class=\"fig-title\">"), "{id}");
            let frame = figure.frame();
            assert!(frame.contains("<svg class=\"fig\"") && frame.contains("<table>"), "{id}");
            assert!(!frame.contains("NaN") && !frame.contains("inf"), "{id}");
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
}
