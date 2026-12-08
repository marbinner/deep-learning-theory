//! The pages of the figures: each figure on a page of its own that fills the window, and the
//! list of all of them. An article shows a figure as a card that opens the figure's page.

use std::collections::BTreeMap;

use maud::{PreEscaped, html};

use dlt_core::render::render_inline;
use dlt_figures::Figure;

use crate::page::{Ctx, layout, view};

/// Where each figure is shown: the note, and the caption that the note gives it.
pub type Uses = BTreeMap<&'static str, Vec<(usize, String)>>;

pub fn uses(ctx: &Ctx) -> Uses {
    let mut uses = Uses::new();
    for (i, rendered) in ctx.an.rendered.iter().enumerate() {
        // What a note shows of the statements it embeds is counted for those statements.
        for shown in rendered.figures.iter().filter(|shown| shown.note == i) {
            if let Some(figure) = dlt_figures::find(&shown.id) {
                uses.entry(figure.id).or_default().push((i, shown.caption.clone()));
            }
        }
    }
    uses
}

/// The size for which a figure's page is built. The page's script draws the figure again for
/// the room that the window has.
const BUILT: [(&str, &str); 2] = [("width", "1040"), ("height", "600")];

/// A figure on a page of its own: the controls and what the figure is beside it, and the
/// drawing in all the room that is left.
pub fn figure_page(ctx: &Ctx, figure: &Figure, shown: &[(usize, String)]) -> String {
    let args = figure.args(&BUILT).expect("a figure can be drawn at the size of its page");
    let interactive = !figure.controls.is_empty() || figure.sampled;
    let back = match shown.first() {
        Some(&(note, _)) => (ctx.href(note), ctx.vault.notes[note].title.clone()),
        None => ("../".to_string(), "All figures".to_string()),
    };
    let repo = &ctx.cfg.repo_url;
    let main = html! {
        main #content .fv data-figure=(figure.id) {
            header.fv-head {
                p.fig-kind { (figure.kind()) }
                h1.fv-title { (PreEscaped(figure.title_html())) }
                (PreEscaped(figure.controls_html()))
                @if interactive {
                    noscript { p.fv-plain { "The controls need JavaScript. Without it the figure is shown as it was built." } }
                }
            }
            div.fv-stage { div.fig-body { (PreEscaped(figure.body(&args))) } }
            div.fv-notes {
                @if !shown.is_empty() {
                    section {
                        h2 { "What it shows" }
                        @for (note, caption) in shown {
                            p { (PreEscaped(render_inline(ctx.vault, *note, caption, ctx.prefix, &ctx.an.notation))) }
                            p.where { "From " (ctx.note_link(*note)) }
                        }
                    }
                }
                section {
                    h2 { "How it is computed" }
                    p { (PreEscaped(figure.about_html())) }
                    @if interactive {
                        p {
                            "The controls draw the figure again in your browser, with the code that drew it "
                            "when the site was built, compiled to WebAssembly."
                        }
                    }
                }
                section {
                    h2 { "Reading the values" }
                    p {
                        "Point at the drawing to read every value at one position. With the keyboard, move to the "
                        "drawing with Tab and step along it with the arrow keys. The same numbers are in the table under it."
                    }
                }
                p.fv-source {
                    @if repo.is_empty() {
                        code { (figure.file) }
                    } @else {
                        a.external href={ (repo) "/blob/" (ctx.cfg.branch) "/" (figure.file) } { "Source of this figure" }
                    }
                }
            }
        }
    };
    let tools = html! { a href="../" { "All figures" } };
    view(ctx, &figure.title_text(), &figure.about_text(), (&back.0, &back.1), tools, main)
}

/// Every figure, with where it is shown.
pub fn figures_page(ctx: &Ctx, uses: &Uses) -> String {
    let summary = "Every figure of the wiki. Each opens on a page of its own, where its controls are.";
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Figures" }
                p.page-summary { (summary) }
            }
            div.body.gallery {
                @for figure in dlt_figures::all() {
                    @let shown = uses.get(figure.id).map_or(&[][..], Vec::as_slice);
                    @let words = html! {
                        (PreEscaped(figure.about_html()))
                        @if !shown.is_empty() {
                            span.where {
                                "Shown on "
                                @for (k, (note, _)) in shown.iter().enumerate() {
                                    @if k > 0 { ", " }
                                    (ctx.note_link(*note))
                                }
                            }
                        }
                    };
                    (PreEscaped(figure.card(&format!("{}/", figure.id), &words.into_string(), true)))
                }
                p.graph-note {
                    "A figure is a small program in the repository. To add one, see "
                    code { "AGENTS.md" }
                    ", \"Adding a figure\"."
                }
            }
        }
    };
    layout(ctx, "Figures", summary, main)
}
