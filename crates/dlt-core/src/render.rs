//! Markdown to HTML for one note: wikilinks, build-time maths, callouts, heading anchors and
//! embedded statements. The same pass records every link and embed, which is what the checks
//! and the graph are built from.

use std::collections::HashMap;
use std::ops::Range;

use pulldown_cmark::utils::TextMergeWithOffset;
use pulldown_cmark::{CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd, html};

use crate::math;
use crate::model::{Diagnostic, NoteType};
use crate::notation::Notation;
use crate::quote;
use crate::tex;
use crate::vault::{Note, Vault, slugify};

#[derive(Clone, Debug)]
pub struct TocEntry {
    pub level: u8,
    pub id: String,
    pub text: String,
}

#[derive(Clone, Debug)]
pub enum Resolved {
    Note(usize),
    /// A link to a page that does not exist. `key` is the normalised name.
    Missing {
        key: String,
        written: String,
    },
}

/// Where in a note a link was written. In a statement note this decides what the link means:
/// a statement that mentions a definition uses it, and a proof that cites a lemma rests on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LinkPart {
    /// The statement itself, before the first heading of a statement note.
    Statement,
    /// A section of a statement note whose heading starts with "Proof".
    Proof,
    /// A partial result named under "What is known" on an open problem.
    Known,
    /// Anywhere else.
    Body,
}

pub struct OutLink {
    pub to: Resolved,
    pub line: usize,
    pub part: LinkPart,
}

/// An address within a written note. A link within the same note has no edge in the graph.
pub(crate) struct SectionLink {
    pub to: usize,
    pub id: String,
    pub line: usize,
}

/// A statement note shown in place with `![[Name]]`.
pub struct Embed {
    pub to: usize,
    pub line: usize,
}

/// A formula as written in the note.
pub struct Formula {
    pub tex: String,
    pub line: usize,
}

#[derive(Default)]
pub struct Rendered {
    pub html: String,
    pub toc: Vec<TocEntry>,
    pub links: Vec<OutLink>,
    pub(crate) section_links: Vec<SectionLink>,
    pub embeds: Vec<Embed>,
    /// The note's own formulas, without those of the statements it embeds.
    pub formulas: Vec<Formula>,
    /// The figures that the page shows, with those of the statements it embeds.
    pub figures: Vec<FigureUse>,
    pub diagnostics: Vec<Diagnostic>,
}

/// A figure on a page: which one, the note whose text asks for it, and the caption there, as
/// the note writes it.
#[derive(Clone, Debug)]
pub struct FigureUse {
    pub id: String,
    pub note: usize,
    pub caption: String,
    /// Whether the figure is the picture of the page, which the page shows at its top and
    /// not in its text.
    pub lead: bool,
}

/// Whether the first figure in the text of a note becomes the picture of its page. It does
/// on a page with a box at the margin to hold it, unless the note names its picture itself.
pub fn leads_with_its_figure(note: &crate::vault::Note) -> bool {
    note.image.is_none() && (note.kind.is_knowledge() || note.kind.is_statement())
}

/// What a rendering pass works with.
#[derive(Clone, Copy)]
struct Env<'a> {
    vault: &'a Vault,
    /// Path from the page being written back to the site root.
    prefix: &'a str,
    /// The meaning of every symbol, once it is known. Without it the pass only reads the
    /// note (links, embeds, formulas) and compiles no mathematics.
    notation: Option<&'a Notation>,
    /// The note whose first figure is the picture of the page being written, if it has one:
    /// the page shows that figure at its top, and the text goes on without it.
    leads: Option<usize>,
}

/// What is being rendered, which decides what is allowed in it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// The body of any note that is not a statement.
    Article,
    /// The statement part of a statement note, on its own page.
    Statement,
    /// The sections that follow the statement.
    Rest,
    /// The statement part of a statement note, shown inside another page.
    Embedded,
}

enum Frame {
    WikiLink,
    /// A Markdown link; `own_tag` when we wrote the opening tag ourselves.
    Link {
        own_tag: bool,
    },
    Quote,
    Callout {
        kind: String,
        close: &'static str,
        cited: bool,
        line: usize,
    },
}

/// Callouts that would state a definition or a result in the middle of a page. Those are
/// statement notes, embedded where they are needed, so that each exists once.
const STATEMENT_CALLOUTS: [(&str, &str); 8] = [
    ("definition", "definitions"),
    ("theorem", "results"),
    ("proposition", "results"),
    ("lemma", "results"),
    ("corollary", "results"),
    ("heuristic", "results"),
    ("empirical", "results"),
    ("conjecture", "conjectures"),
];

/// Callouts that assert something about the state of the field and therefore need a source.
const EVIDENCE_CALLOUTS: [&str; 1] = ["contested"];

fn callout_label(kind: &str) -> String {
    let label = match kind {
        "claim" => "In one sentence",
        "theorem" => "Theorem",
        "proposition" => "Proposition",
        "lemma" => "Lemma",
        "corollary" => "Corollary",
        "definition" => "Definition",
        "proof" => "Proof",
        "heuristic" => "Heuristic derivation",
        "empirical" => "Empirical finding",
        "conjecture" => "Conjecture",
        "contested" => "Contested",
        "open" => "Open question",
        "intuition" => "Intuition",
        "example" => "Example",
        "notation" => "Notation",
        "warning" => "Caution",
        "note" => "Note",
        other => {
            let mut chars = other.chars();
            return match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            };
        }
    };
    label.to_string()
}

/// Parse the `[!type]`, optional fold marker and title that open an Obsidian callout.
fn parse_callout_head(text: &str) -> Option<(String, Option<char>, &str)> {
    let rest = text.strip_prefix("[!")?;
    let end = rest.find(']')?;
    let kind = &rest[..end];
    if kind.is_empty() || !kind.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    let mut rest = &rest[end + 1..];
    let fold = match rest.chars().next() {
        Some(c @ ('+' | '-')) => {
            rest = &rest[1..];
            Some(c)
        }
        _ => None,
    };
    Some((kind.to_ascii_lowercase(), fold, rest.trim_start()))
}

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

/// Address of a note's page as seen from a page whose path to the site root is `prefix`.
pub fn note_href(prefix: &str, note: &Note) -> String {
    match note.kind {
        NoteType::Home if prefix.is_empty() => "./".to_string(),
        NoteType::Home => prefix.to_string(),
        _ => format!("{prefix}wiki/{}/", note.slug),
    }
}

/// Address used for a link to a page that has not been written.
pub fn wanted_href(prefix: &str, name: &str) -> String {
    format!("{prefix}wanted/#{}", slugify(name))
}

fn is_image(file: &str) -> bool {
    let lower = file.to_ascii_lowercase();
    [".png", ".jpg", ".jpeg", ".svg", ".gif", ".webp"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

/// Render the note `idx` for a page whose path back to the site root is `prefix`.
///
/// Rendering takes two passes over the vault, because what a symbol means in a note depends
/// on the notes it builds on, which is only known once every note has been read. The first
/// pass, without `notation`, collects links, embeds and formulas. The second writes the page.
pub fn render(vault: &Vault, idx: usize, prefix: &str, notation: Option<&Notation>) -> Rendered {
    let note = &vault.notes[idx];
    let env = Env {
        vault,
        prefix,
        notation,
        leads: leads_with_its_figure(note).then_some(idx),
    };
    let mut r = Rendered::default();
    if note.kind.is_statement() {
        let parts = note.statement_parts();
        let statement = render_source(&mut r, env, idx, parts.statement, note.body_line, Mode::Statement);
        let rest = render_source(&mut r, env, idx, parts.rest, parts.rest_line, Mode::Rest);
        r.html = statement_box(vault, idx, prefix, &statement, false);
        r.html.push_str(&rest);
    } else {
        r.html = render_source(&mut r, env, idx, &note.body, note.body_line, Mode::Article);
    }
    r
}

/// A line of Markdown that belongs to note `idx`, such as the meaning of a symbol it declares,
/// as HTML without a surrounding paragraph.
pub fn render_inline(vault: &Vault, idx: usize, text: &str, prefix: &str, notation: &Notation) -> String {
    let env = Env {
        vault,
        prefix,
        notation: Some(notation),
        leads: None,
    };
    let mut scratch = Rendered::default();
    let html = render_source(&mut scratch, env, idx, text, 0, Mode::Embedded);
    let html = html.trim();
    html.strip_prefix("<p>")
        .and_then(|inner| inner.strip_suffix("</p>"))
        .unwrap_or(html)
        .to_string()
}

/// The statement of the statement note `idx` alone, without its frame.
pub fn render_statement(vault: &Vault, idx: usize, prefix: &str, notation: &Notation) -> String {
    let env = Env {
        vault,
        prefix,
        notation: Some(notation),
        leads: None,
    };
    let note = &vault.notes[idx];
    let mut scratch = Rendered::default();
    render_source(
        &mut scratch,
        env,
        idx,
        note.statement_parts().statement,
        note.body_line,
        Mode::Embedded,
    )
}

/// What a page that shows a statement says of how far the statement has been checked. The
/// page of the statement says it in full.
fn checked_mark(note: &Note) -> String {
    let by = note.checked_by.as_deref().unwrap_or("somebody other than its writer");
    let (class, label, title) = match (note.review.as_deref(), note.is_original()) {
        (Some("source-checked"), _) => ("checked", "Checked", format!("Compared with its source by {by}")),
        (Some("independently-checked"), _) => ("checked", "Checked", format!("Checked independently of its author by {by}")),
        (Some("expert-reviewed"), _) => ("checked", "Expert-reviewed", format!("Reviewed by {by}")),
        (Some("stub"), _) => return String::new(),
        (_, true) => ("unchecked", "Unchecked", "Nobody but its author has checked this yet".to_string()),
        (_, false) => (
            "unchecked",
            "Unchecked",
            "Nobody has compared this statement with its source yet".to_string(),
        ),
    };
    format!(
        " <span class=\"statement-state statement-{class}\" title=\"{}\">{label}</span>",
        esc(&title)
    )
}

/// The box that shows the statement of note `idx` inside another page.
fn render_embed(env: Env, idx: usize) -> String {
    let note = &env.vault.notes[idx];
    // What is wrong inside the statement is reported where the statement lives, not here.
    let mut scratch = Rendered::default();
    let inner = render_source(
        &mut scratch,
        env,
        idx,
        note.statement_parts().statement,
        note.body_line,
        Mode::Embedded,
    );
    statement_box(env.vault, idx, env.prefix, &inner, true)
}

/// A statement in its frame: what kind of statement it is, its name, where it comes from.
fn statement_box(vault: &Vault, idx: usize, prefix: &str, inner: &str, embedded: bool) -> String {
    let note = &vault.notes[idx];
    let mut classes = format!("statement statement-{}", note.kind.key());
    if let Some(rigor) = &note.rigor {
        classes.push_str(&format!(" rigor-{}", esc(rigor)));
    }
    if note.is_original() {
        classes.push_str(" original");
    }
    let id = if embedded {
        format!(" id=\"stmt-{}\"", note.slug)
    } else {
        String::new()
    };
    let mut out = format!("<section class=\"{classes}\"{id}><div class=\"statement-head\">");
    out.push_str(&format!("<span class=\"statement-label\">{}</span>", note.statement_label()));
    if embedded {
        out.push_str(&format!(
            " <a class=\"statement-name\" href=\"{}\">{}</a>",
            esc(&note_href(prefix, note)),
            // The label already says what kind of statement this is.
            esc(note.title.strip_suffix(" (definition)").unwrap_or(&note.title))
        ));
    }
    if let Some(source) = note.linked("source").first().and_then(|l| vault.resolve(&l.target)) {
        let paper = &vault.notes[source];
        let locator = note.locator.as_deref().map(|l| format!(", {}", esc(l))).unwrap_or_default();
        out.push_str(&format!(
            " <span class=\"statement-source\">(<a class=\"wikilink cite\" href=\"{}\" title=\"{}\">{}</a>{locator})</span>",
            esc(&note_href(prefix, paper)),
            esc(&paper.title),
            esc(&paper.cite)
        ));
    }
    if note.is_original() {
        out.push_str(" <span class=\"badge badge-original\">Original, not peer reviewed</span>");
    }
    if embedded {
        out.push_str(&checked_mark(note));
    }
    out.push_str("</div><div class=\"statement-body\">");
    out.push_str(inner);
    out.push_str("</div>");
    let assumptions: Vec<String> = note
        .linked("assumes")
        .iter()
        .filter_map(|l| vault.resolve(&l.target))
        .map(|a| {
            let to = &vault.notes[a];
            format!(
                "<a class=\"wikilink\" href=\"{}\">{}</a>",
                esc(&note_href(prefix, to)),
                esc(&to.title)
            )
        })
        .collect();
    if embedded && !assumptions.is_empty() {
        out.push_str(&format!("<div class=\"statement-foot\">Assumes: {}</div>", assumptions.join(", ")));
    }
    out.push_str("</section>");
    out
}

/// The target of a paragraph that holds nothing but `![[Name]]`, and the index of the event
/// that closes the paragraph.
fn sole_embed(events: &[(Event, Range<usize>)], i: usize) -> Option<(String, usize)> {
    let (
        Event::Start(Tag::Image {
            link_type: LinkType::WikiLink { .. },
            dest_url,
            ..
        }),
        _,
    ) = events.get(i + 1)?
    else {
        return None;
    };
    if is_image(dest_url) {
        return None;
    }
    let close = (i + 2..events.len()).find(|&j| matches!(events[j].0, Event::End(TagEnd::Image)))?;
    matches!(events.get(close + 1)?.0, Event::End(TagEnd::Paragraph)).then(|| (dest_url.to_string(), close + 1))
}

/// Render `src`, a part of the body of note `idx` that starts on line `first_line` of its file.
/// Links, embeds, headings and diagnostics are added to `r`; the HTML is returned.
fn render_source(r: &mut Rendered, env: Env, idx: usize, src: &str, first_line: usize, mode: Mode) -> String {
    let (vault, prefix) = (env.vault, env.prefix);
    let note = &vault.notes[idx];
    let line_at = |offset: usize| first_line + src.as_bytes()[..offset.min(src.len())].iter().filter(|b| **b == b'\n').count();
    let path = note.display_path.as_str();
    let mut part = if mode == Mode::Statement || mode == Mode::Embedded {
        LinkPart::Statement
    } else {
        LinkPart::Body
    };

    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_MATH
        | Options::ENABLE_WIKILINKS;
    let mut events: Vec<(Event, Range<usize>)> = TextMergeWithOffset::new(Parser::new_ext(src, options).into_offset_iter()).collect();

    let mut out: Vec<Event> = Vec::with_capacity(events.len() + 16);
    let mut stack: Vec<Frame> = Vec::new();
    // Replacement for the text of a wikilink that has no explicit display text.
    let mut swap_text: Option<String> = None;
    // Set while the title line of a callout is being written.
    let mut title_open = false;
    let mut heading_ids: HashMap<String, usize> = HashMap::new();
    let mut in_comment = false;
    let mut in_code = false;

    let mut i = 0;
    while i < events.len() {
        let (event, range) = events[i].clone();
        let line = line_at(range.start);
        match event {
            // ---- Callouts ---------------------------------------------------------------
            Event::Start(Tag::BlockQuote(_)) => {
                let head = match (events.get(i + 1), events.get(i + 2)) {
                    (Some((Event::Start(Tag::Paragraph), _)), Some((Event::Text(text), _))) => {
                        parse_callout_head(text).map(|(kind, fold, rest)| (kind, fold, rest.to_string()))
                    }
                    _ => None,
                };
                match head {
                    // An embedded statement is shown without its list of symbols: the
                    // statement's own page has it, and so does every symbol on hover.
                    Some((kind, _, _)) if kind == "notation" && mode == Mode::Embedded => {
                        let mut depth = 0;
                        while i < events.len() {
                            match events[i].0 {
                                Event::Start(Tag::BlockQuote(_)) => depth += 1,
                                Event::End(TagEnd::BlockQuote(_)) => depth -= 1,
                                _ => {}
                            }
                            i += 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        continue;
                    }
                    Some((kind, fold, rest)) => {
                        if let Some((_, folder)) = STATEMENT_CALLOUTS.iter().find(|(k, _)| *k == kind) {
                            r.diagnostics.push(Diagnostic::error(
                                "inline-statement",
                                path,
                                Some(line),
                                format!(
                                    "a `{kind}` callout states something that belongs in a note of its own: write it in `{folder}/` and show it here with `![[Name]]`"
                                ),
                            ));
                        }
                        let label = esc(&callout_label(&kind));
                        let (open, close) = match fold {
                            Some(mark) => (
                                format!(
                                    "<details class=\"callout callout-{kind}\"{}><summary class=\"callout-title\"><span class=\"callout-label\">{label}</span> ",
                                    if mark == '+' { " open" } else { "" }
                                ),
                                "</div></details>",
                            ),
                            None => (
                                format!(
                                    "<div class=\"callout callout-{kind}\"><div class=\"callout-title\"><span class=\"callout-label\">{label}</span> "
                                ),
                                "</div></div>",
                            ),
                        };
                        out.push(Event::Html(open.into()));
                        stack.push(Frame::Callout {
                            kind,
                            close,
                            cited: false,
                            line,
                        });
                        title_open = true;
                        // Drop the paragraph start and the `[!type]` marker; the rest of the
                        // first line is the title and goes through the normal pipeline.
                        events[i + 2].0 = Event::Text(rest.into());
                        i += 2;
                        continue;
                    }
                    None => {
                        stack.push(Frame::Quote);
                        out.push(event);
                    }
                }
            }
            Event::SoftBreak | Event::HardBreak if title_open => {
                title_open = false;
                out.push(Event::Html(close_title(&stack).into()));
                out.push(Event::Start(Tag::Paragraph));
            }
            Event::End(TagEnd::Paragraph) if title_open => {
                title_open = false;
                out.push(Event::Html(close_title(&stack).into()));
            }
            Event::End(TagEnd::BlockQuote(_)) => match stack.pop() {
                Some(Frame::Callout { kind, close, cited, line }) => {
                    out.push(Event::Html(close.into()));
                    if !cited && EVIDENCE_CALLOUTS.contains(&kind.as_str()) {
                        r.diagnostics.push(Diagnostic::warning(
                            "uncited-claim",
                            path,
                            Some(line),
                            format!("a `{kind}` callout must link to the papers or statements it reports on"),
                        ));
                    }
                }
                _ => out.push(event),
            },

            // ---- Headings ---------------------------------------------------------------
            Event::Start(Tag::Heading { level, classes, attrs, .. }) => {
                let mut text = String::new();
                for (inner, _) in &events[i + 1..] {
                    match inner {
                        Event::End(TagEnd::Heading(_)) => break,
                        Event::Text(t) | Event::Code(t) | Event::InlineMath(t) => text.push_str(t),
                        _ => {}
                    }
                }
                let base = match slugify(&text) {
                    s if s.is_empty() => "section".to_string(),
                    s => s,
                };
                let count = heading_ids.entry(base.clone()).or_insert(0);
                *count += 1;
                let id = if *count == 1 { base } else { format!("{base}-{count}") };
                let depth = level as u8;
                if note.kind == NoteType::OpenProblem && depth <= 2 {
                    part = if depth == 2 && text.trim() == "What is known" {
                        LinkPart::Known
                    } else {
                        LinkPart::Body
                    };
                }
                if mode == Mode::Rest && depth <= 2 {
                    part = if text.trim_start().to_ascii_lowercase().starts_with("proof") {
                        LinkPart::Proof
                    } else {
                        LinkPart::Body
                    };
                }
                if depth == 1 {
                    r.diagnostics.push(Diagnostic::warning(
                        "h1-in-body",
                        path,
                        Some(line),
                        "start sections at `##`; the page title is generated from the note's title".to_string(),
                    ));
                }
                r.toc.push(TocEntry {
                    level: depth,
                    id: id.clone(),
                    text,
                });
                out.push(Event::Start(Tag::Heading {
                    level,
                    id: Some(id.into()),
                    classes,
                    attrs,
                }));
            }

            // ---- Wikilinks --------------------------------------------------------------
            Event::Start(Tag::Link {
                link_type: LinkType::WikiLink { has_pothole },
                dest_url,
                ..
            }) => {
                let (target, heading) = match dest_url.split_once('#') {
                    Some((t, h)) => (t.trim(), Some(h.trim())),
                    None => (dest_url.trim(), None),
                };
                let anchor = heading.map(|h| format!("#{}", slugify(h))).unwrap_or_default();
                if let Some(id) = anchor.strip_prefix('#')
                    && let Some(to) = if target.is_empty() { Some(idx) } else { vault.resolve(target) }
                {
                    r.section_links.push(SectionLink {
                        to,
                        id: id.to_string(),
                        line,
                    });
                }
                let (href, class, tip, display) = if target.is_empty() {
                    (anchor, "wikilink", None, heading.map(str::to_string))
                } else {
                    match vault.resolve(target) {
                        Some(n) => {
                            let to = &vault.notes[n];
                            r.links.push(OutLink {
                                to: Resolved::Note(n),
                                line,
                                part,
                            });
                            let is_paper = to.kind == NoteType::Paper;
                            if is_paper || to.kind.is_statement() {
                                mark_cited(&mut stack);
                            }
                            let display = match (is_paper, heading) {
                                (true, _) => Some(to.cite.clone()),
                                (false, Some(h)) => Some(format!("{target} § {h}")),
                                (false, None) => None,
                            };
                            // A citation says which paper it is. A link to a note carries no
                            // tooltip: the preview of the note says more, and the summary of a
                            // note would be written out again on every link to it.
                            let tip = is_paper.then(|| to.title.clone());
                            (
                                format!("{}{anchor}", note_href(prefix, to)),
                                if is_paper { "wikilink cite" } else { "wikilink" },
                                tip,
                                display,
                            )
                        }
                        None => {
                            r.links.push(OutLink {
                                to: Resolved::Missing {
                                    key: crate::vault::norm(target),
                                    written: target.to_string(),
                                },
                                line,
                                part,
                            });
                            (
                                wanted_href(prefix, target),
                                "wikilink new",
                                Some(format!("{target} (not written yet)")),
                                None,
                            )
                        }
                    }
                };
                let tip = tip.map(|tip| format!(" title=\"{}\"", esc(&tip))).unwrap_or_default();
                out.push(Event::InlineHtml(
                    format!("<a href=\"{}\" class=\"{class}\"{tip}>", esc(&href)).into(),
                ));
                stack.push(Frame::WikiLink);
                swap_text = if has_pothole { None } else { display };
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                let external = ["https://", "http://", "mailto:"].iter().any(|scheme| dest_url.starts_with(scheme));
                if external {
                    out.push(Event::InlineHtml(
                        format!("<a href=\"{}\" class=\"external\" rel=\"noopener\">", esc(&dest_url)).into(),
                    ));
                    stack.push(Frame::Link { own_tag: true });
                } else {
                    if let Some(id) = dest_url.strip_prefix('#') {
                        // Markdown links use the literal fragment, including its case.
                        if !id.is_empty() && !id.eq_ignore_ascii_case("top") && !id.contains('%') {
                            r.section_links.push(SectionLink {
                                to: idx,
                                id: id.to_string(),
                                line,
                            });
                        }
                    } else {
                        r.diagnostics.push(Diagnostic::error(
                            "relative-link",
                            path,
                            Some(line),
                            format!("link to \"{dest_url}\": link to other notes with [[wikilinks]], not Markdown paths"),
                        ));
                    }
                    stack.push(Frame::Link { own_tag: false });
                    out.push(events[i].0.clone());
                }
            }
            Event::End(TagEnd::Link) => match stack.pop() {
                Some(Frame::WikiLink) => {
                    swap_text = None;
                    // Like Wikipedia, pull a plural or other suffix into the link: [[kernel]]s.
                    if let Some((Event::Text(next), _)) = events.get(i + 1) {
                        let cut = next.chars().take_while(|c| c.is_ascii_lowercase()).count();
                        if cut > 0 {
                            let (trail, rest) = (next[..cut].to_string(), next[cut..].to_string());
                            out.push(Event::Text(trail.into()));
                            events[i + 1].0 = Event::Text(rest.into());
                        }
                    }
                    out.push(Event::InlineHtml("</a>".into()));
                }
                Some(Frame::Link { own_tag: true }) => out.push(Event::InlineHtml("</a>".into())),
                _ => out.push(event),
            },

            // ---- Embedded statements ----------------------------------------------------
            Event::Start(Tag::Paragraph) if !title_open && sole_embed(&events, i).is_some() => {
                let (written, close) = sole_embed(&events, i).expect("checked by the guard");
                let target = written.split('#').next().unwrap_or("").trim();
                match vault.resolve(target) {
                    Some(n) if vault.notes[n].kind.is_statement() => {
                        if mode == Mode::Article {
                            r.embeds.push(Embed { to: n, line });
                            out.push(Event::Html(render_embed(env, n).into()));
                        } else {
                            r.diagnostics.push(Diagnostic::error(
                                "nested-embed",
                                path,
                                Some(line),
                                format!("a statement note cannot embed another statement; link to [[{target}]] instead"),
                            ));
                        }
                    }
                    Some(n) => r.diagnostics.push(Diagnostic::error(
                        "bad-embed",
                        path,
                        Some(line),
                        format!(
                            "[[{target}]] is a {} note; only statements (definition, assumption, result, conjecture) and images can be embedded",
                            vault.notes[n].kind.key()
                        ),
                    )),
                    None => r.diagnostics.push(Diagnostic::error(
                        "unknown-embed",
                        path,
                        Some(line),
                        format!("![[{target}]] matches no note; an embed needs a statement note that exists"),
                    )),
                }
                i = close + 1;
                continue;
            }

            // ---- Images -----------------------------------------------------------------
            Event::Start(Tag::Image { link_type, dest_url, .. }) => {
                let mut alt = String::new();
                while i + 1 < events.len() {
                    i += 1;
                    match &events[i].0 {
                        Event::End(TagEnd::Image) => break,
                        Event::Text(t) | Event::Code(t) => alt.push_str(t),
                        _ => {}
                    }
                }
                let file = dest_url.trim();
                let names_statement = matches!(link_type, LinkType::WikiLink { .. })
                    && vault
                        .resolve(file.split('#').next().unwrap_or(""))
                        .is_some_and(|n| vault.notes[n].kind.is_statement());
                if names_statement {
                    r.diagnostics.push(Diagnostic::error(
                        "inline-embed",
                        path,
                        Some(line),
                        format!("put ![[{file}]] on a line of its own, with a blank line before and after"),
                    ));
                } else if !matches!(link_type, LinkType::WikiLink { .. }) || !is_image(file) {
                    r.diagnostics.push(Diagnostic::error(
                        "bad-embed",
                        path,
                        Some(line),
                        format!("\"{file}\": only statement notes and images stored in the vault's assets folder can be embedded"),
                    ));
                } else {
                    if !vault.root.join("assets").join(file).is_file() {
                        r.diagnostics.push(Diagnostic::error(
                            "missing-image",
                            path,
                            Some(line),
                            format!("the image \"{file}\" is not in the vault's assets folder"),
                        ));
                    }
                    out.push(Event::InlineHtml(
                        format!(
                            "<img src=\"{prefix}assets/wiki/{}\" alt=\"{}\" loading=\"lazy\">",
                            esc(file),
                            esc(&alt)
                        )
                        .into(),
                    ));
                }
            }

            // ---- Text, maths, raw HTML --------------------------------------------------
            Event::Text(text) => {
                // With spaces in the destination Markdown leaves the entire link as text.
                // Read only the text the parser left in prose, never code examples.
                if !in_code && text.contains("](#") {
                    for rest in text.split("](#").skip(1) {
                        if let Some((name, _)) = rest.split_once(')')
                            && name.contains(' ')
                        {
                            r.diagnostics.push(Diagnostic::warning(
                                "literal-section-link",
                                path,
                                Some(line),
                                format!("the link to \"{name}\" prints as text because the address has spaces. Write [[#{name}]] or [[#{name}|link text]]"),
                            ));
                        }
                    }
                }
                out.push(Event::Text(swap_text.take().map(Into::into).unwrap_or(text)));
            }
            Event::InlineMath(tex) | Event::DisplayMath(tex) => {
                let display = matches!(events[i].0, Event::DisplayMath(_));
                r.formulas.push(Formula {
                    tex: tex.to_string(),
                    line,
                });
                if let Some(notation) = env.notation {
                    out.push(math_event(&tex, display, path, line, &mut r.diagnostics, notation, idx));
                }
            }
            Event::Html(raw) | Event::InlineHtml(raw) => {
                // A comment is dropped. One that spans several lines arrives line by line, and in a file with
                // the line ends of Windows the end of its last line arrives on its own.
                if in_comment || raw.trim_start().starts_with("<!--") {
                    in_comment = !raw.contains("-->");
                } else if !raw.trim().is_empty() {
                    r.diagnostics.push(Diagnostic::error(
                        "raw-html",
                        path,
                        Some(line),
                        "raw HTML is not allowed in notes; use Markdown, callouts and wikilinks".to_string(),
                    ));
                    out.push(Event::Text(raw));
                }
            }

            // ---- The words of the source -------------------------------------------------
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) if lang.as_ref() == quote::FENCE => {
                let mut words = String::new();
                while i + 1 < events.len() {
                    i += 1;
                    match &events[i].0 {
                        Event::End(TagEnd::CodeBlock) => break,
                        Event::Text(t) => words.push_str(t),
                        _ => {}
                    }
                }
                let source = note.linked("source").first().and_then(|link| vault.resolve(&link.target));
                let parts = quote::parts(&words);
                let count: usize = parts.iter().map(Vec::len).sum();
                let wrong = if !note.kind.is_statement() || mode == Mode::Article || mode == Mode::Rest {
                    Some("a `quote` block holds the words in which the source of a statement states it. It stands in the note of the statement, before the first heading".to_string())
                } else if source.is_none() {
                    Some("a `quote` block holds the words of the `source` of the statement, and this note names none".to_string())
                } else if quote::blocks(&note.body).len() > 1 {
                    Some("a statement has one `quote` block: put the passages into one, with `[...]` between them".to_string())
                } else if !quote::balanced(&words) {
                    Some("a formula of the quote opens with a dollar sign and does not close: close it, or write `\\$` for a dollar sign that is one".to_string())
                } else if count < quote::FEWEST {
                    Some(format!(
                        "the quote has {count} words outside its formulas, and fewer than {} could be found in any paper: quote the sentence that states it",
                        quote::FEWEST
                    ))
                } else if count > quote::MOST {
                    Some(format!(
                        "the quote has {count} words, and at most {} are wanted: quote the passage that states it, and write `[...]` for what you leave out",
                        quote::MOST
                    ))
                } else {
                    parts.iter().find(|part| part.len() < quote::FEWEST_IN_PART).map(|part| {
                        format!(
                            "the part \"{}\" of the quote has fewer than {} words outside formulas, and so few could be found anywhere: quote more of the passage on that side of `[...]`, or leave the part out",
                            part.join(" "),
                            quote::FEWEST_IN_PART
                        )
                    })
                };
                match (wrong, source) {
                    (Some(message), _) => r.diagnostics.push(Diagnostic::error("bad-quote", path, Some(line), message)),
                    (None, Some(source)) => {
                        let paper = &vault.notes[source];
                        let place = note
                            .locator
                            .as_deref()
                            .map(|locator| format!(", {}", esc(locator)))
                            .unwrap_or_default();
                        out.push(Event::Html(
                            format!(
                                "<details class=\"source-words\"><summary>In the words of {}{place}</summary><blockquote>{}</blockquote></details>",
                                esc(&paper.cite),
                                quote::shown(&words)
                            )
                            .into(),
                        ));
                    }
                    (None, None) => {}
                }
            }

            // ---- Interactive figures ----------------------------------------------------
            // A `figure` block defines a figure, which the vault has read: it shows nothing
            // where it stands, and the figure is the picture of its note.
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) if lang.as_ref() == "figure" => {
                while i + 1 < events.len() {
                    i += 1;
                    if matches!(&events[i].0, Event::End(TagEnd::CodeBlock)) {
                        break;
                    }
                }
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(lang))) if lang.as_ref() == "widget" => {
                let mut spec = String::new();
                while i + 1 < events.len() {
                    i += 1;
                    match &events[i].0 {
                        Event::End(TagEnd::CodeBlock) => break,
                        Event::Text(t) => spec.push_str(t),
                        _ => {}
                    }
                }
                // One `name: value` on each line: the figure, and what the reader is told about it.
                let (mut id, mut caption, mut stray) = ("", None, None);
                for (k, entry) in spec.lines().enumerate().filter(|(_, entry)| !entry.trim().is_empty()) {
                    match entry.split_once(':').map(|(name, value)| (name.trim(), value.trim())) {
                        Some(("id", value)) => id = value,
                        Some(("caption", value)) if !value.is_empty() => caption = Some((value, line + 1 + k)),
                        _ => stray = Some(entry.trim()),
                    }
                }
                let mut bad = |message: String| r.diagnostics.push(Diagnostic::error("bad-widget", path, Some(line), message));
                if id.is_empty() || slugify(id) != id {
                    bad("a widget block needs an `id:` line naming the figure, in lower-case-with-hyphens".to_string());
                } else if let Some(entry) = stray {
                    bad(format!(
                        "a widget block has an `id:` line and a `caption:` line, and nothing else: `{entry}`"
                    ));
                } else if let Some(figure) = dlt_figures::find(id) {
                    match caption {
                        None => bad(format!(
                            "the figure `{id}` needs a `caption:` line that says what it shows and which statements it illustrates"
                        )),
                        Some((text, caption_line)) => {
                            let caption = render_source(r, env, idx, text, caption_line, mode);
                            let caption = caption.trim();
                            let caption = caption
                                .strip_prefix("<p>")
                                .and_then(|inner| inner.strip_suffix("</p>"))
                                .unwrap_or(caption);
                            // The figure is computed for the page only, not for the pass
                            // that reads the note.
                            // The page holds a card for the figure: a small picture of it, its
                            // title and the caption. The figure itself has a page of its own,
                            // which the card opens. The first pass only reads the note, and
                            // does without the picture.
                            // The first figure of a page is its picture. The page shows it
                            // at its top, so the text has no card for it.
                            let lead = env.leads == Some(idx) && r.figures.iter().all(|shown| shown.note != idx);
                            if !lead {
                                let href = format!("{}figures/{id}/", env.prefix);
                                out.push(Event::Html(figure.card(&href, caption, env.notation.is_some()).into()));
                            }
                            r.figures.push(FigureUse {
                                id: id.to_string(),
                                note: idx,
                                caption: text.to_string(),
                                lead,
                            });
                        }
                    }
                } else {
                    let known: Vec<String> = dlt_figures::all().iter().map(|figure| format!("`{}`", figure.id)).collect();
                    r.diagnostics.push(Diagnostic::error(
                        "unknown-widget",
                        path,
                        Some(line),
                        format!(
                            "there is no figure `{id}`; the figures are {}. A figure is a `figure` block in a note or a module of the crate `dlt-figures`",
                            known.join(", ")
                        ),
                    ));
                }
            }

            Event::Start(Tag::CodeBlock(_)) => {
                in_code = true;
                out.push(event);
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code = false;
                out.push(event);
            }
            other => out.push(other),
        }
        i += 1;
    }

    let mut markup = String::new();
    html::push_html(&mut markup, out.into_iter());
    markup
}

fn close_title(stack: &[Frame]) -> &'static str {
    match stack.last() {
        Some(Frame::Callout { close, .. }) if close.ends_with("</details>") => "</summary><div class=\"callout-body\">",
        _ => "</div><div class=\"callout-body\">",
    }
}

fn mark_cited(stack: &mut [Frame]) {
    for frame in stack {
        if let Frame::Callout { cited, .. } = frame {
            *cited = true;
        }
    }
}

/// A formula of note `idx` as markup, with every symbol that has a meaning there marked.
fn math_event(
    tex: &str,
    display: bool,
    path: &str,
    line: usize,
    diags: &mut Vec<Diagnostic>,
    notation: &Notation,
    idx: usize,
) -> Event<'static> {
    let marks: Vec<math::Mark> = tex::atoms(tex, &|key| notation.resolve(idx, key).is_some())
        .into_iter()
        .filter(|atom| atom.known)
        .filter_map(|atom| {
            notation.resolve(idx, &atom.key).map(|entry| math::Mark {
                extent: atom.extent,
                id: notation.entries[entry].tag.clone(),
                braced: atom.bare_script,
                risky: atom.after_command,
            })
        })
        .collect();
    match math::render_marked(tex, display, &marks) {
        Ok(markup) => Event::InlineHtml(markup.into()),
        Err(message) => {
            diags.push(Diagnostic::error(
                "bad-math",
                path,
                Some(line),
                format!("the formula does not compile: {message}"),
            ));
            Event::InlineHtml(format!("<code class=\"math-error\">{}</code>", esc(tex)).into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_callout_head;

    #[test]
    fn callout_heads() {
        assert_eq!(
            parse_callout_head("[!theorem] Benign overfitting"),
            Some(("theorem".to_string(), None, "Benign overfitting"))
        );
        assert_eq!(
            parse_callout_head("[!proof]- Sketch"),
            Some(("proof".to_string(), Some('-'), "Sketch"))
        );
        assert_eq!(parse_callout_head("[!Note]"), Some(("note".to_string(), None, "")));
        assert_eq!(parse_callout_head("[not a callout]"), None);
    }
}
