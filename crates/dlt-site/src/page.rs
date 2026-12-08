//! Page templates. The layout follows an encyclopedia article: sidebar, title, short
//! description, infobox, contents, body, references, "what links here", categories.

use maud::{DOCTYPE, Markup, PreEscaped, html};

use dlt_core::analyze::Analysis;
use dlt_core::config::Config;
use dlt_core::model::{NoteType, REVIEW_VALUES, STATUS_VALUES, value_label};
use dlt_core::render::{TocEntry, note_href, wanted_href};
use dlt_core::vault::{LinkRef, Note, Vault, display_author};

pub struct Ctx<'a> {
    pub cfg: &'a Config,
    pub vault: &'a Vault,
    pub an: &'a Analysis,
    /// Path from the page being written back to the site root: "", "../" or "../../".
    pub prefix: &'a str,
}

impl Ctx<'_> {
    fn href(&self, i: usize) -> String {
        note_href(self.prefix, &self.vault.notes[i])
    }

    fn note_link(&self, i: usize) -> Markup {
        let note = &self.vault.notes[i];
        html! { a.wikilink href=(self.href(i)) title=(note.summary) { (note.title) } }
    }

    /// Link for a wikilink target that may or may not exist.
    fn target_link(&self, target: &str) -> Markup {
        match self.vault.resolve(target) {
            Some(i) => self.note_link(i),
            None => html! {
                a.wikilink.new href=(wanted_href(self.prefix, target)) title={ (target) " (not written yet)" } { (target) }
            },
        }
    }

    fn link_list(&self, links: &[LinkRef]) -> Markup {
        html! {
            @for (k, link) in links.iter().enumerate() {
                @if k > 0 { ", " }
                (self.target_link(&link.target))
            }
        }
    }
}

pub fn layout(ctx: &Ctx, title: &str, description: &str, main: Markup) -> String {
    let pre = ctx.prefix;
    let home = if pre.is_empty() { "./" } else { pre };
    let cfg = ctx.cfg;
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title {
                    @if title == cfg.title { (title) } @else { (title) " · " (cfg.title) }
                }
                meta name="description" content=(description);
                link rel="stylesheet" href={ (pre) "assets/katex/katex.min.css" };
                link rel="stylesheet" href={ (pre) "assets/style.css" };
                script defer src={ (pre) "assets/site.js" } {}
            }
            body data-prefix=(pre) {
                a.skip href="#content" { "Skip to content" }
                header.topbar {
                    a.brand href=(home) {
                        span.brand-mark aria-hidden="true" { "∇" }
                        span.brand-text { (cfg.title) }
                    }
                    form.search role="search" autocomplete="off" {
                        input #search-input type="search" placeholder="Search the wiki" aria-label="Search the wiki";
                        ul #search-results hidden {}
                    }
                }
                div.shell {
                    nav.sidebar aria-label="Site" {
                        @for (section, items) in &ctx.an.nav {
                            div.nav-section {
                                h2 { (section) }
                                ul {
                                    @for &i in items {
                                        li { a href=(ctx.href(i)) { (ctx.vault.notes[i].title) } }
                                    }
                                }
                            }
                        }
                        div.nav-section {
                            h2 { "Tools" }
                            ul {
                                li { a href={ (pre) "all/" } { "All pages" } }
                                li { a href={ (pre) "wanted/" } { "Wanted pages" } }
                                li { a href={ (pre) "graph.json" } { "Graph data (JSON)" } }
                                li { a href={ (pre) "llms.txt" } { "llms.txt" } }
                            }
                        }
                    }
                    main #content { (main) }
                }
                footer.footer {
                    p {
                        (cfg.title) " is an open wiki. Every page states how far it has been checked; "
                        "treat drafts as unverified."
                    }
                    @if !cfg.repo_url.is_empty() {
                        p { a.external href=(cfg.repo_url) { "Source and contributions on GitHub" } }
                    }
                }
            }
        }
    }
    .into_string()
}

fn encode_path(path: &str) -> String {
    path.replace(' ', "%20")
}

fn tabs(ctx: &Ctx, note: &Note) -> Markup {
    let raw = match note.kind {
        NoteType::Home => format!("{}home.md", ctx.prefix),
        _ => format!("{}wiki/{}.md", ctx.prefix, note.slug),
    };
    let repo = &ctx.cfg.repo_url;
    let path = encode_path(&note.display_path);
    html! {
        ul.page-tabs {
            li.current { "Read" }
            li { a href=(raw) { "Source" } }
            @if !repo.is_empty() {
                li { a href={ (repo) "/edit/" (ctx.cfg.branch) "/" (path) } { "Edit" } }
                li { a href={ (repo) "/commits/" (ctx.cfg.branch) "/" (path) } { "History" } }
            }
        }
    }
}

fn badges(note: &Note) -> Markup {
    html! {
        p.badges {
            span.badge.badge-type { (note.kind.label()) }
            @if let Some(status) = &note.status {
                span class={ "badge badge-status-" (status) } title="How well the field understands this" {
                    (value_label(&STATUS_VALUES, status).unwrap_or(status))
                }
            }
            @if let Some(review) = &note.review {
                span class={ "badge badge-review-" (review) } title="How far this page has been checked" {
                    (value_label(&REVIEW_VALUES, review).unwrap_or(review))
                }
            }
        }
    }
}

fn review_notice(note: &Note) -> Markup {
    let text = match note.review.as_deref() {
        Some("stub") => "This page is a stub: an outline that still needs its content.",
        Some("draft") => "This page is a draft. Its claims have not yet been checked against the cited sources.",
        _ => return html! {},
    };
    html! { p.notice { (text) } }
}

fn infobox(ctx: &Ctx, note: &Note) -> Markup {
    if note.kind == NoteType::Paper {
        return html! {
            aside.infobox aria-label="Bibliographic details" {
                h2 { "Paper" }
                dl {
                    dt { "Authors" }
                    dd { (note.authors.iter().map(|a| display_author(a)).collect::<Vec<_>>().join(", ")) }
                    @if let Some(year) = note.year { dt { "Year" } dd { (year) } }
                    @if let Some(venue) = &note.venue { dt { "Published in" } dd { (venue) } }
                    @if let Some(id) = &note.arxiv {
                        dt { "arXiv" }
                        dd { a.external href={ "https://arxiv.org/abs/" (id) } { (id) } }
                    }
                    @if let Some(doi) = &note.doi {
                        dt { "DOI" }
                        dd { a.external href={ "https://doi.org/" (doi) } { (doi) } }
                    }
                    @if let Some(url) = &note.url {
                        dt { "Link" }
                        dd { a.external href=(url) { "Full text" } }
                    }
                }
            }
        };
    }
    if !note.kind.is_knowledge() {
        return html! {};
    }
    let rows: [(&str, &[LinkRef]); 6] = [
        ("Part of", &note.home),
        ("Prerequisites", &note.prerequisites),
        ("Frameworks", &note.frameworks),
        ("Model systems", &note.models),
        ("Architectures", &note.architectures),
        ("Explains", &note.explains),
    ];
    html! {
        aside.infobox aria-label="At a glance" {
            h2 { (note.kind.label()) }
            dl {
                @if let Some(status) = &note.status {
                    dt { "Understanding" }
                    dd { (value_label(&STATUS_VALUES, status).unwrap_or(status)) }
                }
                @for (label, links) in rows {
                    @if !links.is_empty() {
                        dt { (label) }
                        dd { (ctx.link_list(links)) }
                    }
                }
            }
        }
    }
}

/// Insert the table of contents before the first section heading, as an encyclopedia does.
fn with_contents(body: &str, toc: &[TocEntry]) -> String {
    let sections = toc.iter().filter(|e| e.level == 2).count();
    let Some(at) = body.find("<h2") else { return body.to_string() };
    if sections < 3 {
        return body.to_string();
    }
    let contents = html! {
        nav.toc aria-label="Contents" {
            p.toc-title { "Contents" }
            ol {
                @for entry in toc.iter().filter(|e| e.level == 2 || e.level == 3) {
                    li class={ "toc-l" (entry.level) } { a href={ "#" (entry.id) } { (entry.text) } }
                }
            }
        }
    };
    format!("{}{}{}", &body[..at], contents.into_string(), &body[at..])
}

fn reference(ctx: &Ctx, i: usize) -> Markup {
    let paper = &ctx.vault.notes[i];
    let mut authors: Vec<String> = paper.authors.iter().take(8).map(|a| display_author(a)).collect();
    if paper.authors.len() > 8 {
        authors.push("et al.".to_string());
    }
    html! {
        li id={ "ref-" (paper.slug) } {
            (authors.join(", "))
            @if let Some(year) = paper.year { " (" (year) "). " } @else { ". " }
            a.wikilink href=(ctx.href(i)) { (paper.title) }
            ". "
            @if let Some(venue) = &paper.venue { em { (venue) } ". " }
            @if let Some(id) = &paper.arxiv { a.external href={ "https://arxiv.org/abs/" (id) } { "arXiv:" (id) } " " }
            @if let Some(doi) = &paper.doi { a.external href={ "https://doi.org/" (doi) } { "doi:" (doi) } }
        }
    }
}

pub fn article(ctx: &Ctx, i: usize) -> String {
    let note = &ctx.vault.notes[i];
    let rendered = &ctx.an.rendered[i];
    let is_home = note.kind == NoteType::Home;
    let title = if is_home { ctx.cfg.title.as_str() } else { note.title.as_str() };

    let mut cited = ctx.an.cites[i].clone();
    cited.sort_by_key(|&p| ctx.vault.notes[p].name.clone());
    let mut backlinks = ctx.an.backlinks[i].clone();
    backlinks.sort_by_key(|&b| ctx.vault.notes[b].title.to_lowercase());

    let main = html! {
        article {
            header.page-head {
                (tabs(ctx, note))
                h1.page-title { (title) }
                p.page-summary { (note.summary) }
                @if !is_home && note.kind != NoteType::Meta { (badges(note)) }
            }
            (review_notice(note))
            (infobox(ctx, note))
            div.body { (PreEscaped(with_contents(&rendered.html, &rendered.toc))) }
            @if !cited.is_empty() && note.kind != NoteType::Paper {
                section.references {
                    h2 #references { "References" }
                    ol { @for &p in &cited { (reference(ctx, p)) } }
                }
            }
            @if !backlinks.is_empty() && !is_home {
                details.backlinks {
                    summary {
                        @if note.kind == NoteType::Paper { "Cited by " } @else { "What links here " }
                        span.count { "(" (backlinks.len()) ")" }
                    }
                    ul { @for &b in &backlinks { li { (ctx.note_link(b)) } } }
                }
            }
            @if !is_home {
                p.categories {
                    "Categories: "
                    a href={ (ctx.prefix) "all/#" (note.kind.key()) } { (note.kind.plural()) }
                    @for link in &note.home { " · " (ctx.target_link(&link.target)) }
                }
            }
        }
    };
    layout(ctx, title, &note.summary, main)
}

pub fn all_pages(ctx: &Ctx) -> String {
    let mut groups: Vec<(NoteType, Vec<usize>)> = Vec::new();
    for kind in NoteType::ALL.into_iter().filter(|kind| *kind != NoteType::Home) {
        let mut notes: Vec<usize> = (0..ctx.vault.notes.len()).filter(|&i| ctx.vault.notes[i].kind == kind).collect();
        notes.sort_by_key(|&i| ctx.vault.notes[i].title.to_lowercase());
        if !notes.is_empty() {
            groups.push((kind, notes));
        }
    }
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "All pages" }
                p.page-summary { "Every page in the wiki, grouped by type." }
            }
            div.body {
                @for (kind, notes) in &groups {
                    h2 id=(kind.key()) { (kind.plural()) " " span.count { "(" (notes.len()) ")" } }
                    ul.page-list {
                        @for &i in notes {
                            li { (ctx.note_link(i)) span.gloss { " — " (ctx.vault.notes[i].summary) } }
                        }
                    }
                }
            }
        }
    };
    layout(ctx, "All pages", "Every page in the wiki, grouped by type.", main)
}

pub fn wanted_pages(ctx: &Ctx) -> String {
    let mut wanted: Vec<_> = ctx.an.wanted.values().collect();
    wanted.sort_by(|a, b| {
        (b.listed_on.len() + b.linked_from.len())
            .cmp(&(a.listed_on.len() + a.linked_from.len()))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    let description = "Pages that are planned but not written yet. Each one is an open invitation.";
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Wanted pages" }
                p.page-summary { (description) }
            }
            div.body {
                p {
                    (wanted.len()) " pages are listed on a hub but not written. To write one, follow "
                    (ctx.target_link("Contributing")) ". Pages that more notes link to come first."
                }
                ul.page-list.wanted-list {
                    @for w in &wanted {
                        li id=(w.slug) {
                            strong { (w.name) }
                            @if let Some(gloss) = &w.gloss { span.gloss { " — " (gloss) } }
                            span.where {
                                " Listed on "
                                @for (k, &hub) in w.listed_on.iter().enumerate() {
                                    @if k > 0 { ", " }
                                    (ctx.note_link(hub))
                                }
                                @if !w.linked_from.is_empty() {
                                    "; linked from "
                                    @for (k, &from) in w.linked_from.iter().enumerate() {
                                        @if k > 0 { ", " }
                                        (ctx.note_link(from))
                                    }
                                }
                                "."
                            }
                        }
                    }
                }
            }
        }
    };
    layout(ctx, "Wanted pages", description, main)
}

pub fn not_found(ctx: &Ctx) -> String {
    let main = html! {
        article {
            header.page-head { h1.page-title { "Page not found" } }
            div.body {
                p { "There is no page at this address. Try the search box, or browse " a href={ (ctx.prefix) "all/" } { "all pages" } "." }
            }
        }
    };
    layout(ctx, "Page not found", "There is no page at this address.", main)
}
