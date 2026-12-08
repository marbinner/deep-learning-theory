//! Markdown to HTML for one note: wikilinks, build-time maths, callouts, heading anchors.
//! The same pass records every link, which is what the checks and the graph are built from.

use std::collections::HashMap;
use std::ops::Range;

use pulldown_cmark::utils::TextMergeWithOffset;
use pulldown_cmark::{CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd, html};

use crate::math;
use crate::model::{Diagnostic, NoteType};
use crate::vault::{Note, Vault, slugify};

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

pub struct OutLink {
    pub to: Resolved,
    pub line: usize,
}

#[derive(Default)]
pub struct Rendered {
    pub html: String,
    pub toc: Vec<TocEntry>,
    pub links: Vec<OutLink>,
    pub diagnostics: Vec<Diagnostic>,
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

/// Callouts that assert something about the world and therefore need a source.
const EVIDENCE_CALLOUTS: [&str; 7] = [
    "theorem",
    "proposition",
    "lemma",
    "heuristic",
    "empirical",
    "conjecture",
    "contested",
];

fn callout_label(kind: &str) -> String {
    let label = match kind {
        "claim" => "In one sentence",
        "theorem" => "Theorem",
        "proposition" => "Proposition",
        "lemma" => "Lemma",
        "definition" => "Definition",
        "proof" => "Proof",
        "heuristic" => "Heuristic derivation",
        "empirical" => "Empirical finding",
        "conjecture" => "Conjecture",
        "contested" => "Contested",
        "open" => "Open question",
        "intuition" => "Intuition",
        "example" => "Example",
        "question" => "Check your understanding",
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

pub fn render(vault: &Vault, idx: usize, prefix: &str) -> Rendered {
    let note = &vault.notes[idx];
    let src = note.body.as_str();
    let mut r = Rendered::default();
    let line_at = |offset: usize| note.body_line + src.as_bytes()[..offset.min(src.len())].iter().filter(|b| **b == b'\n').count();
    let path = note.display_path.as_str();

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
                    Some((kind, fold, rest)) => {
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
                            format!("a `{kind}` callout must cite the paper it comes from, as a wikilink to a paper note"),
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
                let (href, class, tip, display) = if target.is_empty() {
                    (anchor, "wikilink", String::new(), heading.map(str::to_string))
                } else {
                    match vault.resolve(target) {
                        Some(n) => {
                            let to = &vault.notes[n];
                            r.links.push(OutLink {
                                to: Resolved::Note(n),
                                line,
                            });
                            let is_paper = to.kind == NoteType::Paper;
                            if is_paper {
                                mark_cited(&mut stack);
                            }
                            let display = match (is_paper, heading) {
                                (true, _) => Some(to.cite.clone()),
                                (false, Some(h)) => Some(format!("{target} § {h}")),
                                (false, None) => None,
                            };
                            let tip = if is_paper { to.title.clone() } else { to.summary.clone() };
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
                            });
                            (
                                wanted_href(prefix, target),
                                "wikilink new",
                                format!("{target} (not written yet)"),
                                None,
                            )
                        }
                    }
                };
                out.push(Event::InlineHtml(
                    format!("<a href=\"{}\" class=\"{class}\" title=\"{}\">", esc(&href), esc(&tip)).into(),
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
                    if !dest_url.starts_with('#') {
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
                if !matches!(link_type, LinkType::WikiLink { .. }) || !is_image(file) {
                    r.diagnostics.push(Diagnostic::error(
                        "bad-embed",
                        path,
                        Some(line),
                        format!("\"{file}\": only images stored in the vault's assets folder can be embedded, as ![[file.png]]"),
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
            Event::Text(text) => match swap_text.take() {
                Some(replacement) => out.push(Event::Text(replacement.into())),
                None => out.push(Event::Text(text)),
            },
            Event::InlineMath(tex) => out.push(math_event(&tex, false, path, line, &mut r.diagnostics)),
            Event::DisplayMath(tex) => out.push(math_event(&tex, true, path, line, &mut r.diagnostics)),
            Event::Html(raw) | Event::InlineHtml(raw) => {
                if !raw.trim_start().starts_with("<!--") {
                    r.diagnostics.push(Diagnostic::error(
                        "raw-html",
                        path,
                        Some(line),
                        "raw HTML is not allowed in notes; use Markdown, callouts and wikilinks".to_string(),
                    ));
                    out.push(Event::Text(raw));
                }
            }

            // ---- Interactive figures ----------------------------------------------------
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
                let id = spec.lines().find_map(|l| l.strip_prefix("id:")).map(str::trim).unwrap_or("");
                if id.is_empty() || slugify(id) != id {
                    r.diagnostics.push(Diagnostic::error(
                        "bad-widget",
                        path,
                        Some(line),
                        "a widget block needs an `id:` line naming the figure, in lower-case-with-hyphens".to_string(),
                    ));
                } else {
                    out.push(Event::Html(
                        format!(
                            "<figure class=\"widget\" data-widget=\"{id}\"><div class=\"widget-placeholder\">Interactive figure <code>{id}</code> (not built yet)</div></figure>"
                        )
                        .into(),
                    ));
                }
            }

            other => out.push(other),
        }
        i += 1;
    }

    html::push_html(&mut r.html, out.into_iter());
    r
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

fn math_event(tex: &str, display: bool, path: &str, line: usize, diags: &mut Vec<Diagnostic>) -> Event<'static> {
    match math::render(tex, display) {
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
