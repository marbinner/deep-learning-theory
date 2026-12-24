//! The pages of the figures: each figure on a page of its own that fills the window, and the
//! list of all of them. An article shows a figure as a card that opens the figure's page.

use std::collections::BTreeMap;
use std::sync::Mutex;

use maud::{PreEscaped, html};

use dlt_core::render::render_inline;
use dlt_figures::Figure;

use crate::page::{Ctx, LICENSE, Page, layout, view};
use crate::pictures;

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

/// A figure as a picture without words, `width` pixels wide and `height` high: what stands
/// for the figure, and for a page whose picture it is. A figure computes its data to be drawn,
/// so each picture is made once, however many pages show it.
pub fn still(figure: &Figure, width: u32, height: u32) -> String {
    static MADE: Mutex<BTreeMap<(&'static str, u32, u32), String>> = Mutex::new(BTreeMap::new());
    let mut made = MADE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    made.entry((figure.id, width, height))
        .or_insert_with(|| figure.still(f64::from(width), f64::from(height)))
        .clone()
}

/// The size for which a figure's page is built. The page's script draws the figure again for
/// the room that the window has.
const BUILT: [(&str, &str); 2] = [("width", "1040"), ("height", "600")];

/// A figure on a page of its own. The window holds all of it: the title and the controls,
/// the drawing in all the room that is left, and the caption under it. What else there is to
/// say is on a sheet that the reader opens. Without the script the page is a page like any
/// other, and scrolls.
pub fn figure_page(ctx: &Ctx, figure: &Figure, shown: &[(usize, String)]) -> String {
    let args = figure.args(&BUILT).expect("a figure can be drawn at the size of its page");
    let drawing = figure.drawing(&args);
    let interactive = !figure.controls.is_empty() || figure.sampled;
    // A diagram is a few shapes, with no axes to move along and no values to read.
    let diagram = figure.is_diagram();
    // A figure that a note defines in a `figure` block: the note, and the block, which the
    // page hands to the browser to draw the figure again.
    let home = figure
        .is_written_in_a_note()
        .then(|| ctx.vault.notes.iter().position(|note| note.display_path == figure.file))
        .flatten();
    let spec = dlt_figures::formula::spec_of(figure.id);
    let back = match (shown.first(), home) {
        (Some(&(note, _)), _) | (None, Some(note)) => (ctx.href(note), ctx.vault.notes[note].title.clone()),
        (None, None) => ("../".to_string(), "All figures".to_string()),
    };
    let caption = |note: usize, text: &str| PreEscaped(render_inline(ctx.vault, note, text, ctx.prefix, &ctx.an.notation));
    let repo = &ctx.cfg.repo_url;
    let main = html! {
        main #content .fv .fv-diagram[diagram] data-figure=(figure.id) data-spec=[spec] {
            header.fv-head {
                div.fv-name {
                    p.fig-kind { (figure.kind()) }
                    h1.fv-title { (PreEscaped(figure.title_html())) }
                }
                (PreEscaped(figure.controls_html()))
                @if interactive {
                    noscript { p.fv-plain { "The controls need JavaScript. Without it the figure is shown as it was built." } }
                }
            }
            div.fv-stage {
                div.fv-top {
                    div.fv-legend { (PreEscaped(drawing.legend)) }
                    @if !diagram { div.fv-zoom hidden {
                        button type="button" data-zoom="in" title="Zoom in" aria-label="Zoom in" { "+" }
                        button type="button" data-zoom="out" title="Zoom out" aria-label="Zoom out" { "\u{2212}" }
                        button type="button" data-zoom="home" disabled { "Whole figure" }
                    } }
                }
                div.fig-body { (PreEscaped(drawing.picture)) }
            }
            div.fv-foot {
                p.fv-caption {
                    @match shown.first() {
                        Some((note, text)) => (caption(*note, text)),
                        None => (PreEscaped(figure.about_html())),
                    }
                }
                button.fv-more type="button" hidden aria-expanded="false" aria-controls="fv-sheet" { "About this figure" }
            }
            aside.fv-sheet #fv-sheet tabindex="-1" aria-label="About this figure" {
                button.fv-close type="button" hidden aria-label="Close" { "\u{00d7}" }
                @if !shown.is_empty() {
                    section {
                        h2 { "What it shows" }
                        @for (note, text) in shown {
                            p { (caption(*note, text)) }
                            p.where { "From " (ctx.note_link(*note)) }
                        }
                    }
                }
                section {
                    h2 { @if diagram { "How it is drawn" } @else { "How it is computed" } }
                    p { (PreEscaped(figure.about_html())) }
                    @if let Some(note) = home {
                        p.where { @if diagram { "Its shapes are written in " } @else { "Its formulas are written in " } (ctx.note_link(note)) "." }
                    }
                    @if interactive {
                        p {
                            "The controls draw the figure again in your browser, with the code that drew it "
                            "when the site was built, compiled to WebAssembly."
                        }
                    }
                }
                @if !diagram { section.fv-help {
                    h2 { "Reading and moving" }
                    p { "Point at the drawing to read every value at one position." }
                    p {
                        "Drag the drawing to move it, and turn the wheel or pinch to zoom. Over the numbers of an "
                        "axis, the wheel changes that axis alone. A double click shows the whole figure again."
                    }
                    p {
                        "With the keyboard, move to the drawing with Tab. The arrow keys step along it, "
                        kbd { "+" } " and " kbd { "\u{2212}" } " zoom, Shift with an arrow key moves, and "
                        kbd { "0" } " shows the whole figure."
                    }
                } }
                section.fv-picture {
                    h2 { "This figure as a picture" }
                    p {
                        a href={ (ctx.prefix) (pictures::path(figure)) } {
                            img src={ (ctx.prefix) (pictures::path(figure)) } alt=(figure.title_text())
                                width=(pictures::WIDTH) height=(pictures::HEIGHT) loading="lazy" decoding="async";
                        }
                    }
                    p {
                        "You may use it in a talk, a course, an article or a post, under the licence "
                        a.external rel="license" href=(LICENSE) { "CC BY 4.0" }
                        ". Credit it as \"" (pictures::credit(ctx.cfg)) "\" and link to this page where you can."
                    }
                }
                div.fv-table { (PreEscaped(drawing.table)) }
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
    let (title, about, path) = (figure.title_text(), figure.about_text(), format!("figures/{}/", figure.id));
    view(ctx, &Page::of(&title, &about, &path), (&back.0, &back.1), tools, main)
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
    layout(ctx, &Page::of("Figures", summary, "figures/"), main)
}
