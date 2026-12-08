//! Page templates. The layout follows an encyclopedia article: sidebar, title, short
//! description, infobox, contents, body, references, "what links here", categories.

use maud::{DOCTYPE, Markup, PreEscaped, html};

use std::collections::{BTreeMap, BTreeSet};

use dlt_core::analyze::{Analysis, Wanted};
use dlt_core::bib::{self, Author, Name};
use dlt_core::config::Config;
use dlt_core::model::{CONJECTURE_STATUS_VALUES, LINK_PROPS, NoteType, REVIEW_VALUES, STATUS_VALUES, value_label};
use dlt_core::notation::Entry;
use dlt_core::render::{TocEntry, esc, note_href, render_inline, render_statement, wanted_href};
use dlt_core::vault::{Note, Vault, display_author, slugify};

pub struct Ctx<'a> {
    pub cfg: &'a Config,
    pub vault: &'a Vault,
    pub an: &'a Analysis,
    /// Path from the page being written back to the site root: "", "../" or "../../".
    pub prefix: &'a str,
    /// What the page adds to the addresses of the stylesheet, the script and the module, so
    /// that a browser fetches them again when they have changed.
    pub stamp: &'a str,
}

impl Ctx<'_> {
    pub(crate) fn href(&self, i: usize) -> String {
        note_href(self.prefix, &self.vault.notes[i])
    }

    pub(crate) fn note_link(&self, i: usize) -> Markup {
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

    /// A paper as it is cited in running text, "Belkin et al. 2019".
    fn cite_link(&self, i: usize) -> Markup {
        let paper = &self.vault.notes[i];
        html! { a.wikilink.cite href=(self.href(i)) title=(paper.title) { (paper.cite) } }
    }

    /// Notes as a comma-separated line of links, in alphabetical order.
    fn note_list(&self, notes: &[usize]) -> Markup {
        let mut notes = notes.to_vec();
        notes.sort_by_key(|&i| self.vault.notes[i].title.to_lowercase());
        notes.dedup();
        html! {
            @for (k, &i) in notes.iter().enumerate() {
                @if k > 0 { ", " }
                @if self.vault.notes[i].kind == NoteType::Paper { (self.cite_link(i)) } @else { (self.note_link(i)) }
            }
        }
    }

    /// Notes as a list with what each one is and says.
    fn described_list(&self, notes: &[usize]) -> Markup {
        let mut notes = notes.to_vec();
        notes.sort_by_key(|&i| self.vault.notes[i].title.to_lowercase());
        html! {
            ul.page-list {
                @for &i in &notes {
                    @let note = &self.vault.notes[i];
                    li {
                        @if note.kind.is_statement() { span.kind-tag { (note.statement_label()) } " " }
                        (self.note_link(i))
                        span.gloss { " — " (note.summary) }
                    }
                }
            }
        }
    }
}

fn head(ctx: &Ctx, title: &str, description: &str) -> Markup {
    let pre = ctx.prefix;
    let cfg = ctx.cfg;
    // The stylesheet and the script are named with the stamp of this build, so that a browser
    // never shows the page with the ones it kept from an earlier build.
    let stamp = ctx.stamp;
    html! {
        head {
            meta charset="utf-8";
            meta name="viewport" content="width=device-width, initial-scale=1";
            title {
                @if title == cfg.title { (title) } @else { (title) " · " (cfg.title) }
            }
            meta name="description" content=(description);
            link rel="stylesheet" href={ (pre) "assets/katex/katex.min.css" };
            link rel="stylesheet" href={ (pre) "assets/style.css?v=" (stamp) };
            script defer src={ (pre) "assets/site.js?v=" (stamp) } {}
        }
    }
}

/// A page that fills the window: a figure, or the graph. In place of the sidebar it has a
/// narrow bar with the way back, so that what it shows has all the room. `back` is the page
/// to go back to and its name, `tools` stands at the end of the bar, and `main` is the
/// `main` element with the id `content`.
pub fn view(ctx: &Ctx, title: &str, description: &str, back: (&str, &str), tools: Markup, main: Markup) -> String {
    let pre = ctx.prefix;
    let home = if pre.is_empty() { "./" } else { pre };
    html! {
        (DOCTYPE)
        html lang="en" {
            (head(ctx, title, description))
            body.view data-prefix=(pre) data-stamp=(ctx.stamp) {
                a.skip href="#content" { "Skip to content" }
                header.viewbar {
                    a.brand href=(home) title={ (ctx.cfg.title) ": front page" } {
                        span.brand-mark aria-hidden="true" { "∇" }
                        span.brand-text { (ctx.cfg.title) }
                    }
                    a.view-back href=(back.0) data-back {
                        span aria-hidden="true" { "←" }
                        " "
                        (back.1)
                    }
                    span.view-tools { (tools) }
                }
                (main)
            }
        }
    }
    .into_string()
}

pub fn layout(ctx: &Ctx, title: &str, description: &str, main: Markup) -> String {
    let pre = ctx.prefix;
    let home = if pre.is_empty() { "./" } else { pre };
    let cfg = ctx.cfg;
    html! {
        (DOCTYPE)
        html lang="en" {
            (head(ctx, title, description))
            body data-prefix=(pre) data-stamp=(ctx.stamp) {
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
                                li { a href={ (pre) "bibliography/" } { "Bibliography" } }
                                li { a href={ (pre) "graph/" } { "Graph" } }
                                li { a href={ (pre) "map/" } { "Map of statements" } }
                                li { a href={ (pre) "figures/" } { "Figures" } }
                                li { a href={ (pre) "all/" } { "All pages" } }
                                li { a href={ (pre) "wanted/" } { "Wanted pages" } }
                                li { a href={ (pre) "symbols/" } { "Symbol index" } }
                                li { a href={ (pre) "research/" } { "Original research" } }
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
    let type_label = if note.kind.is_statement() {
        note.statement_label()
    } else {
        note.kind.label()
    };
    html! {
        p.badges {
            span.badge.badge-type { (type_label) }
            @if let Some(status) = &note.status {
                @if note.kind == NoteType::Conjecture {
                    span class={ "badge badge-conjecture-" (status) } title="Whether the conjecture has been settled" {
                        (value_label(&CONJECTURE_STATUS_VALUES, status).unwrap_or(status))
                    }
                } @else {
                    span class={ "badge badge-status-" (status) } title="How well the field understands this" {
                        (value_label(&STATUS_VALUES, status).unwrap_or(status))
                    }
                }
            }
            @if note.is_original() {
                span.badge.badge-original title="Contributed to this wiki directly; not published elsewhere" {
                    "Original, not peer reviewed"
                }
            }
            @if let Some(review) = &note.review {
                span class={ "badge badge-review-" (review) } title="How far this page has been checked" {
                    (review_label(note, review))
                }
            }
        }
    }
}

/// How far a page has been checked, and by whom if somebody has.
fn review_label(note: &Note, review: &str) -> String {
    let label = value_label(&REVIEW_VALUES, review).unwrap_or(review);
    match &note.checked_by {
        Some(checker) => format!("{label} by {checker}"),
        None => label.to_string(),
    }
}

/// The experiment that a statement names: what it computes, what it found when the site was
/// built, and how to repeat it.
fn experiment(ctx: &Ctx, note: &Note) -> Markup {
    let Some(experiment) = note.experiment.as_deref().and_then(dlt_experiments::find) else {
        return html! {};
    };
    let findings = experiment.findings();
    let repo = &ctx.cfg.repo_url;
    html! {
        section.listing.experiment {
            h2 #experiment { "Experiment" }
            p.experiment-title { (PreEscaped(dlt_experiments::italics(experiment.title))) }
            p { (PreEscaped(dlt_experiments::italics(experiment.method))) }
            table {
                thead { tr { th { "Measured" } th.num { "Value" } th { "Expected" } th { "Holds" } } }
                tbody {
                    @for finding in findings.iter() {
                        tr {
                            td { (PreEscaped(dlt_experiments::italics(&finding.name))) }
                            td.num { (dlt_experiments::number(finding.value)) }
                            td { (finding.expected_text()) }
                            td { @if finding.holds() { "yes" } @else { strong { "no" } } }
                        }
                    }
                }
            }
            p.experiment-note {
                @if note.is_original() {
                    "The statement rests on these numbers. "
                } @else {
                    "This is a numerical check of the statement in one case. It is not taken from the source. "
                }
                "The numbers were computed when the site was built, with a fixed seed, by "
                @if repo.is_empty() {
                    code { (experiment.file) }
                } @else {
                    a.external href={ (repo) "/blob/" (ctx.cfg.branch) "/" (experiment.file) } { code { (experiment.file) } }
                }
                ". They are computed again on every change to the wiki, which is rejected if one of them is no longer as expected. To repeat it: "
                code { "cargo run -- reproduce " (experiment.id) }
                "."
            }
        }
    }
}

fn review_notice(note: &Note) -> Markup {
    let text = match (note.is_original(), note.review.as_deref()) {
        (_, Some("stub")) => "This page is a stub: an outline that still needs its content.",
        (true, Some("independently-checked" | "expert-reviewed")) => {
            let checker = note.checked_by.as_deref().unwrap_or("A second contributor");
            return html! {
                p.notice {
                    "This is an original contribution to the wiki. It has not been peer reviewed. "
                    (checker) " has checked it independently of its author."
                }
            };
        }
        (true, _) => {
            "This is an original contribution to the wiki. It has not been peer reviewed, and nobody but its author has checked it yet."
        }
        (false, Some("draft")) if note.kind.is_statement() => "This statement is a draft. It has not yet been checked against its source.",
        (false, Some("draft")) => "This page is a draft. Its claims have not yet been checked against the cited sources.",
        _ => return html! {},
    };
    html! { p.notice { (text) } }
}

/// The page at an address that a note used to have, or has under another name. It sends the
/// reader on to the note, with the place in the page that the address named.
pub fn moved(title: &str, slug: &str) -> String {
    let to = format!("../{slug}/");
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                title { (title) }
                link rel="canonical" href=(to);
                meta name="robots" content="noindex";
                script { (PreEscaped(format!("location.replace({:?} + location.search + location.hash);", to))) }
                meta http-equiv="refresh" content={ "0; url=" (to) };
            }
            body { p { "This page is at " a href=(to) { (title) } "." } }
        }
    }
    .into_string()
}

/// The picture of a page, for the top of the box at its margin: the figure small and without
/// words, its title, and the caption where the page gives it one. It opens the figure's page.
fn lead_picture(ctx: &Ctx, i: usize) -> Markup {
    let Some(picture) = &ctx.an.pictures[i] else { return html! {} };
    let Some(figure) = dlt_figures::find(&picture.figure) else {
        return html! {};
    };
    let href = format!("{}figures/{}/", ctx.prefix, figure.id);
    html! {
        figure.infobox-image data-widget=(figure.id) {
            a.infobox-picture href=(href) tabindex="-1" aria-hidden="true" {
                (PreEscaped(crate::figures::still(figure, 288, 176)))
            }
            figcaption {
                span.fig-kind { (figure.kind()) }
                a.fig-title href=(href) { (PreEscaped(figure.title_html())) }
                @if let Some(caption) = &picture.caption {
                    span.infobox-caption { (PreEscaped(render_inline(ctx.vault, i, caption, ctx.prefix, &ctx.an.notation))) }
                }
            }
        }
    }
}

fn infobox(ctx: &Ctx, i: usize) -> Markup {
    let note = &ctx.vault.notes[i];
    if note.kind == NoteType::Paper {
        return html! {
            aside.infobox aria-label="Bibliographic details" {
                h2 { "Paper" }
                dl {
                    dt { "Authors" }
                    dd { (author_links(ctx, note, usize::MAX)) }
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
    if !note.kind.is_knowledge() && !note.kind.is_statement() {
        return html! {};
    }
    // One row per link property, in both directions. The forward row shows what the note
    // declares (which may include pages not written yet) and what was read off its text.
    let mut rows: Vec<(&str, Markup)> = Vec::new();
    for (p, prop) in LINK_PROPS.iter().enumerate() {
        if prop.key == "source" {
            continue;
        }
        let declared = &note.links[p];
        let declared_ids: Vec<usize> = declared.iter().filter_map(|l| ctx.vault.resolve(&l.target)).collect();
        let derived: Vec<usize> = ctx
            .an
            .outgoing(i, prop.key)
            .into_iter()
            .filter(|to| !declared_ids.contains(to))
            .collect();
        if !declared.is_empty() || !derived.is_empty() {
            rows.push((
                prop.label,
                html! {
                    @for (k, link) in declared.iter().enumerate() {
                        @if k > 0 { ", " }
                        (ctx.target_link(&link.target))
                    }
                    @if !declared.is_empty() && !derived.is_empty() { ", " }
                    (ctx.note_list(&derived))
                },
            ));
        }
    }
    for prop in LINK_PROPS.iter().filter(|prop| prop.key != "source") {
        let incoming = ctx.an.incoming(i, prop.key);
        if let Some(label) = prop.inverse
            && !incoming.is_empty()
        {
            rows.push((label, ctx.note_list(&incoming)));
        }
    }
    let source = note.linked("source").first().and_then(|l| ctx.vault.resolve(&l.target));
    let heading = if note.kind.is_statement() {
        note.statement_label()
    } else {
        note.kind.label()
    };
    html! {
        aside.infobox aria-label="At a glance" {
            h2 { (heading) }
            (lead_picture(ctx, i))
            dl {
                @if let Some(status) = &note.status {
                    @if note.kind == NoteType::Conjecture {
                        dt { "Status" }
                        dd { (value_label(&CONJECTURE_STATUS_VALUES, status).unwrap_or(status)) }
                    } @else {
                        dt { "Understanding" }
                        dd { (value_label(&STATUS_VALUES, status).unwrap_or(status)) }
                    }
                }
                @if let Some(paper) = source {
                    dt { "Source" }
                    dd {
                        (ctx.cite_link(paper))
                        @if let Some(locator) = &note.locator { ", " (locator) }
                    }
                }
                @if let Some(author) = &note.author {
                    dt { "Contributed by" }
                    dd {
                        (author)
                        @if let Some(date) = &note.date { ", " (date) }
                    }
                }
                @for (label, value) in &rows {
                    dt { (label) }
                    dd { (value) }
                }
                @if !ctx.an.embedded_in[i].is_empty() {
                    dt { "Appears in" }
                    dd { (ctx.note_list(&ctx.an.embedded_in[i])) }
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

/// The parts of a rendered page: what stands before the first heading of a section, and
/// then each such heading with what follows it.
fn sections(html: &str) -> (&str, Vec<(&str, &str)>) {
    let mut starts: Vec<usize> = html.match_indices("<h2").map(|(at, _)| at).collect();
    let lead = &html[..starts.first().copied().unwrap_or(html.len())];
    starts.push(html.len());
    let parts = starts
        .windows(2)
        .map(|pair| {
            let part = &html[pair[0]..pair[1]];
            let end = part.find("</h2>").map_or(part.len(), |at| at + 5);
            (&part[..end], &part[end..])
        })
        .collect();
    (lead, parts)
}

/// A section that ends in a list whose every item is a link, a dash and a description: ways
/// into the wiki. Gives what stands before the list, and the link and the description of
/// each item.
fn ways(content: &str) -> Option<(&str, Vec<(&str, &str)>)> {
    let open = content.find("<ul>")?;
    let close = content.rfind("</ul>")?;
    if close < open || !content[close + 5..].trim().is_empty() || content[open + 4..close].contains("<ul") {
        return None;
    }
    let mut items = Vec::new();
    for item in content[open + 4..close]
        .split("</li>")
        .map(str::trim)
        .filter(|item| !item.is_empty())
    {
        let item = item.strip_prefix("<li>")?.trim();
        let end = item.starts_with("<a ").then(|| item.find("</a>")).flatten()? + 4;
        items.push((&item[..end], item[end..].trim_start().strip_prefix('—')?.trim()));
    }
    (!items.is_empty()).then_some((&content[..open], items))
}

/// "1 page", "3 pages".
fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// The front page: what the wiki is, the ways into it, and what the site offers. The words
/// and the ways in are the home note's. The numbers are counted and the tools are the site's.
pub fn home(ctx: &Ctx, i: usize) -> String {
    let note = &ctx.vault.notes[i];
    let pre = ctx.prefix;
    let notes = &ctx.vault.notes;
    let (lead, parts) = sections(&ctx.an.rendered[i].html);
    let count = |keep: fn(&Note) -> bool| notes.iter().filter(|note| keep(note)).count();
    let planned = ctx.an.wanted.values().filter(|wanted| !wanted.listed_on.is_empty()).count();
    let originals = count(Note::is_original);
    let figures = dlt_figures::all().len();
    let numbers = [
        (count(|note| note.kind.is_knowledge()), "article", "articles", "all/"),
        (count(|note| note.kind.is_statement()), "statement", "statements", "map/"),
        (count(|note| note.kind == NoteType::Paper), "paper", "papers", "bibliography/"),
        (figures, "figure", "figures", "figures/"),
        (planned, "page to write", "pages to write", "wanted/"),
    ];
    // What a hub holds: the pages that name it as their home, and the planned pages it lists.
    let holds = |link: &str| -> Option<String> {
        let href = link.split("href=\"").nth(1)?.split('"').next()?;
        let hub = (0..notes.len()).find(|&n| ctx.href(n) == href)?;
        let written = notes
            .iter()
            .filter(|note| note.linked("home").iter().any(|home| ctx.vault.resolve(&home.target) == Some(hub)))
            .count();
        let planned = ctx.an.wanted.values().filter(|wanted| wanted.listed_on.contains(&hub)).count();
        match (written, planned) {
            (0, 0) => None,
            (0, _) => Some(format!("{planned} planned")),
            (_, 0) => Some(counted(written, "page", "pages")),
            _ => Some(format!("{} · {planned} planned", counted(written, "page", "pages"))),
        }
    };
    let tools = [
        (
            "graph/",
            "Graph",
            "Every page and every link between two pages, to move through.".to_string(),
        ),
        (
            "map/",
            "Map of statements",
            "Definitions, assumptions, results and conjectures, each to the right of what it depends on.".to_string(),
        ),
        (
            "figures/",
            "Figures",
            format!(
                "{}, drawn again in your browser as you move the controls.",
                counted(figures, "interactive figure", "interactive figures")
            ),
        ),
        (
            "bibliography/",
            "Bibliography",
            "Every paper the wiki cites, with search, and as BibTeX.".to_string(),
        ),
        (
            "symbols/",
            "Symbol index",
            "What every symbol stands for, and where that is declared.".to_string(),
        ),
        (
            "research/",
            "Original research",
            format!(
                "{} first published here, kept apart from published work, and the experiments that are run again on every change.",
                match originals {
                    0 => "Conjectures, proofs and derivations".to_string(),
                    _ => counted(originals, "contribution", "contributions"),
                }
            ),
        ),
        (
            "wanted/",
            "Wanted pages",
            format!(
                "{} that nobody has written yet. Each one is an invitation.",
                counted(planned, "planned page", "planned pages")
            ),
        ),
        ("all/", "All pages", "Every page of the wiki, by type.".to_string()),
    ];
    let tools = html! {
        section.home-section {
            div.body { h2 #tools { "Tools" } }
            ul.tools {
                @for (href, name, words) in &tools {
                    li { a.tool-name href={ (pre) (href) } { (name) } span.tool-words { (words) } }
                }
            }
        }
    };
    // The tools stand after the last list of ways in, or before the first section.
    let last_ways = parts.iter().rposition(|(_, content)| ways(content).is_some());
    let main = html! {
        article.home {
            header.home-hero {
                div.home-words {
                    h1.home-title { (ctx.cfg.title) }
                    p.home-lede { (note.summary) }
                    div.body { (PreEscaped(lead)) }
                    ul.home-numbers {
                        @for (number, one, many, href) in numbers {
                            li { a href={ (pre) (href) } { strong { (number) } " " @if number == 1 { (one) } @else { (many) } } }
                        }
                    }
                }
                a.home-graph href={ (pre) "graph/" } {
                    (crate::graphs::sketch(ctx))
                    span { "The graph of all pages" }
                }
            }
            @if last_ways.is_none() { (tools) }
            @for (k, (heading, content)) in parts.iter().enumerate() {
                section.home-section {
                    div.body { (PreEscaped(heading)) }
                    @if let Some((before, items)) = ways(content) {
                        div.body { (PreEscaped(before)) }
                        ul.ways {
                            @for (link, words) in items {
                                li {
                                    span.way-name { (PreEscaped(link)) }
                                    span.way-words { (PreEscaped(words)) }
                                    @if let Some(holds) = holds(link) { span.way-count { (holds) } }
                                }
                            }
                        }
                    } @else {
                        div.body { (PreEscaped(content)) }
                    }
                }
                @if last_ways == Some(k) { (tools) }
            }
        }
    };
    layout(ctx, &ctx.cfg.title, &note.summary, main)
}

pub fn article(ctx: &Ctx, i: usize) -> String {
    let note = &ctx.vault.notes[i];
    if note.kind == NoteType::Home {
        return home(ctx, i);
    }
    let rendered = &ctx.an.rendered[i];
    let title = note.title.as_str();

    let mut cited = ctx.an.cites[i].clone();
    cited.sort_by_key(|&p| ctx.vault.notes[p].name.clone());
    let mut backlinks = ctx.an.backlinks[i].clone();
    backlinks.sort_by_key(|&b| ctx.vault.notes[b].title.to_lowercase());
    // Statements taken from this paper, and original work filed under this article.
    let from_this_paper = if note.kind == NoteType::Paper {
        ctx.an.incoming(i, "source")
    } else {
        Vec::new()
    };
    let research: Vec<usize> = ctx
        .an
        .incoming(i, "about")
        .into_iter()
        .filter(|&s| ctx.vault.notes[s].is_original())
        .collect();

    let main = html! {
        article {
            header.page-head {
                (tabs(ctx, note))
                h1.page-title { (title) }
                p.page-summary { (note.summary) }
                @if note.kind != NoteType::Meta { (badges(note)) }
            }
            (review_notice(note))
            (infobox(ctx, i))
            div.body { (PreEscaped(with_contents(&rendered.html, &rendered.toc))) }
            (experiment(ctx, note))
            @if !from_this_paper.is_empty() {
                section.listing {
                    h2 #statements { "Statements from this paper" }
                    (ctx.described_list(&from_this_paper))
                }
            }
            @if note.kind == NoteType::Paper {
                details.bibtex {
                    summary { "Cite this paper (BibTeX)" }
                    pre { code { (bib::bibtex(note)) } }
                }
            }
            @if !research.is_empty() {
                section.listing.research {
                    h2 #research { "Research on this topic" }
                    p.notice {
                        "Original contributions to this wiki. They have not been peer reviewed; each page says how far it has been checked."
                    }
                    (ctx.described_list(&research))
                }
            }
            @if !cited.is_empty() && note.kind != NoteType::Paper {
                section.references {
                    h2 #references { "References" }
                    ol { @for &p in &cited { (reference(ctx, p)) } }
                }
            }
            @if note.kind != NoteType::Meta { (crate::graphs::neighbourhood(ctx, i)) }
            @if !backlinks.is_empty() {
                details.backlinks {
                    summary {
                        @if note.kind == NoteType::Paper { "Cited by " } @else { "What links here " }
                        span.count { "(" (backlinks.len()) ")" }
                    }
                    ul { @for &b in &backlinks { li { (ctx.note_link(b)) } } }
                }
            }
            p.categories {
                "Categories: "
                a href={ (ctx.prefix) "all/#" (note.kind.key()) } { (note.kind.plural()) }
                @for link in note.linked("home") { " · " (ctx.target_link(&link.target)) }
            }
        }
    };
    layout(ctx, title, &note.summary, main)
}

/// The authors of a paper, each linked to the author index; at most `limit` are named.
fn author_links(ctx: &Ctx, paper: &Note, limit: usize) -> Markup {
    html! {
        @for (k, author) in paper.authors.iter().take(limit).enumerate() {
            @let name = Name::parse(author);
            @if k > 0 { ", " }
            a.author href={ (ctx.prefix) "authors/#" (name.slug()) } { (name.full()) }
        }
        @if paper.authors.len() > limit { ", et al." }
    }
}

/// Every paper the wiki cites, with controls to search and narrow the list.
pub fn bibliography(ctx: &Ctx) -> String {
    let vault = ctx.vault;
    let papers = bib::papers(vault);
    // A paper belongs to the topics whose hub lists it, or lists a page that cites it.
    let mut topics: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for (hub, _) in vault.notes.iter().enumerate().filter(|(_, note)| note.kind == NoteType::Hub) {
        for &page in std::iter::once(&hub).chain(&ctx.an.links[hub]) {
            let cited = ctx.an.cites[page].iter().copied();
            for paper in cited.chain((vault.notes[page].kind == NoteType::Paper).then_some(page)) {
                topics.entry(paper).or_default().insert(hub);
            }
        }
    }
    let mut hubs: Vec<usize> = topics.values().flatten().copied().collect::<BTreeSet<_>>().into_iter().collect();
    hubs.sort_by_key(|&h| vault.notes[h].title.to_lowercase());
    let years: BTreeSet<i64> = papers.iter().filter_map(|&p| vault.notes[p].year).collect();
    let authors = bib::authors(vault).len();
    let summary = "Every paper the wiki cites, with what it shows and which statements come from it.";

    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Bibliography" }
                p.page-summary { (summary) }
            }
            div.body {
                p {
                    (papers.len()) " papers by " (authors) " authors. "
                    a href={ (ctx.prefix) "authors/" } { "Author index" }
                    " · "
                    a href={ (ctx.prefix) "bibliography.bib" } download { "Download all as BibTeX" }
                }
                form.bib-filter #bib-filter role="search" hidden {
                    label {
                        span { "Search" }
                        input type="search" name="q" placeholder="Author, title, venue or key" autocomplete="off";
                    }
                    label {
                        span { "Year" }
                        select name="year" {
                            option value="" { "All years" }
                            @for year in years.iter().rev() { option value=(year) { (year) } }
                        }
                    }
                    label {
                        span { "Topic" }
                        select name="topic" {
                            option value="" { "All topics" }
                            @for &hub in &hubs { option value=(vault.notes[hub].slug) { (vault.notes[hub].title) } }
                        }
                    }
                    label {
                        span { "Order" }
                        select name="order" {
                            option value="newest" { "Newest first" }
                            option value="oldest" { "Oldest first" }
                            option value="author" { "By first author" }
                        }
                    }
                }
                p.bib-count #bib-count aria-live="polite" {}
                ol.bib-list #bib-list {
                    @for &p in &papers {
                        @let paper = &vault.notes[p];
                        @let statements = ctx.an.incoming(p, "source").len();
                        @let cited_on = (0..vault.notes.len()).filter(|&i| i != p && !vault.notes[i].kind.is_statement() && ctx.an.cites[i].contains(&p)).count();
                        @let mine: Vec<usize> = hubs.iter().copied().filter(|h| topics.get(&p).is_some_and(|set| set.contains(h))).collect();
                        @let first = paper.authors.first().map(|a| Name::parse(a).sort_key()).unwrap_or_default();
                        @let text = bib::fold(&format!(
                            "{} {} {} {} {}",
                            paper.authors.iter().map(|a| display_author(a)).collect::<Vec<_>>().join(" "),
                            paper.title,
                            paper.venue.as_deref().unwrap_or(""),
                            paper.year.map(|y| y.to_string()).unwrap_or_default(),
                            paper.name
                        ));
                        li.bib-entry
                            id=(paper.name)
                            data-year=[paper.year]
                            data-author=(first)
                            data-topics=(mine.iter().map(|&h| vault.notes[h].slug.as_str()).collect::<Vec<_>>().join(" "))
                            data-text=(text)
                        {
                            div.bib-ref {
                                (author_links(ctx, paper, usize::MAX))
                                @if let Some(year) = paper.year { " (" (year) "). " } @else { ". " }
                                a.wikilink.bib-title href=(ctx.href(p)) { (paper.title) }
                                ". "
                                @if let Some(venue) = &paper.venue { em { (venue) } ". " }
                                @if let Some(id) = &paper.arxiv { a.external href={ "https://arxiv.org/abs/" (id) } { "arXiv:" (id) } " " }
                                @if let Some(doi) = &paper.doi { a.external href={ "https://doi.org/" (doi) } { "doi:" (doi) } " " }
                                @if paper.arxiv.is_none() && paper.doi.is_none() {
                                    @if let Some(url) = &paper.url { a.external href=(url) { "Full text" } }
                                }
                            }
                            div.bib-meta {
                                code { (paper.name) }
                                @if statements > 0 {
                                    " · "
                                    a href={ (ctx.href(p)) "#statements" } {
                                        (statements) @if statements == 1 { " statement" } @else { " statements" }
                                    }
                                }
                                @if cited_on > 0 { " · cited on " (cited_on) @if cited_on == 1 { " page" } @else { " pages" } }
                                @for &hub in &mine { " · " (ctx.note_link(hub)) }
                            }
                        }
                    }
                }
                p.bib-empty #bib-empty hidden { "No paper matches. Clear the search or choose another year or topic." }
            }
        }
    };
    layout(ctx, "Bibliography", summary, main)
}

/// Every author of a cited paper, by family name, with their papers.
pub fn authors(ctx: &Ctx) -> String {
    let authors = bib::authors(ctx.vault);
    let mut letters: Vec<(String, Vec<&Author>)> = Vec::new();
    for author in &authors {
        let letter = author
            .name
            .sort_key()
            .chars()
            .next()
            .filter(char::is_ascii_alphabetic)
            .map(|c| c.to_ascii_uppercase().to_string())
            .unwrap_or_else(|| "#".to_string());
        match letters.last_mut() {
            Some((last, group)) if *last == letter => group.push(author),
            _ => letters.push((letter, vec![author])),
        }
    }
    let summary = "Everyone who wrote a paper that the wiki cites, by family name.";
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Authors" }
                p.page-summary { (summary) }
            }
            div.body {
                p {
                    (authors.len()) " authors. The papers are in the "
                    a href={ (ctx.prefix) "bibliography/" } { "bibliography" } "."
                }
                nav.letters aria-label="Initial letters" {
                    @for (letter, _) in &letters { a href={ "#letter-" (slugify(letter)) } { (letter) } " " }
                }
                @for (letter, group) in &letters {
                    h2 id={ "letter-" (slugify(letter)) } { (letter) }
                    ul.page-list.author-list {
                        @for author in group {
                            li id=(author.name.slug()) {
                                span.author-name { (author.name.inverted()) }
                                ul {
                                    @for &p in &author.papers {
                                        li { (ctx.cite_link(p)) span.gloss { " — " (ctx.vault.notes[p].title) } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    layout(ctx, "Authors", summary, main)
}

/// The whole bibliography as one BibTeX file, in the order of the citation keys.
pub fn bibtex_file(vault: &Vault) -> String {
    let mut papers = bib::papers(vault);
    papers.sort_by_key(|&p| vault.notes[p].name.clone());
    let entries: Vec<String> = papers.iter().map(|&p| bib::bibtex(&vault.notes[p])).collect();
    entries.join("\n")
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
                            li {
                                @if kind == &NoteType::Result { span.kind-tag { (ctx.vault.notes[i].statement_label()) } " " }
                                (ctx.note_link(i))
                                span.gloss { " — " (ctx.vault.notes[i].summary) }
                            }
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
                            " " span.wanted-kind { (w.kind.label().to_lowercase()) }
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

// ---- Cards --------------------------------------------------------------------------------
// A card is the preview that a link or a symbol shows on hover. Each is a small file of its
// own, fetched when it is first needed. Its links are written relative to the site root, and
// the script that shows the card completes them for the page it is shown on.

/// The preview of a note: what it is, its summary, and for a statement the statement itself.
pub fn note_card(ctx: &Ctx, i: usize) -> String {
    let note = &ctx.vault.notes[i];
    let kind = if note.kind.is_statement() {
        note.statement_label()
    } else {
        note.kind.label()
    };
    let source = note.linked("source").first().and_then(|l| ctx.vault.resolve(&l.target));
    let review = note.review.as_deref().and_then(|r| value_label(&REVIEW_VALUES, r));
    let status = match note.kind {
        NoteType::Conjecture => note.status.as_deref().and_then(|s| value_label(&CONJECTURE_STATUS_VALUES, s)),
        _ => note.status.as_deref().and_then(|s| value_label(&STATUS_VALUES, s)),
    };
    let picture = ctx.an.pictures[i].as_ref().and_then(|picture| dlt_figures::find(&picture.figure));
    html! {
        div.card {
            @if let Some(figure) = picture {
                span.card-image { (PreEscaped(crate::figures::still(figure, 168, 96))) }
            }
            div.card-kind {
                (kind)
                @if let Some(paper) = source {
                    " · " (ctx.vault.notes[paper].cite)
                    @if let Some(locator) = &note.locator { ", " (locator) }
                }
                @if let Some(status) = status { " · " (status) }
            }
            a.card-title href=(ctx.href(i)) { (note.title) }
            @if note.kind.is_statement() {
                div.card-body { (PreEscaped(render_statement(ctx.vault, i, ctx.prefix, &ctx.an.notation))) }
            } @else if note.kind == NoteType::Paper {
                p.card-line {
                    (note.authors.iter().take(4).map(|a| display_author(a)).collect::<Vec<_>>().join(", "))
                    @if note.authors.len() > 4 { " et al." }
                    @if let Some(year) = note.year { " (" (year) ")" }
                    @if let Some(venue) = &note.venue { ". " em { (venue) } }
                    "."
                }
                p.card-summary { (note.summary) }
            } @else {
                p.card-summary { (note.summary) }
            }
            @if note.is_original() || review.is_some() {
                div.card-foot {
                    @if note.is_original() { "Original, not peer reviewed. " }
                    @if let Some(review) = review { (review) "." }
                }
            }
        }
    }
    .into_string()
}

/// The preview of a symbol: what it stands for and where that is declared.
pub fn symbol_card(ctx: &Ctx, e: usize) -> String {
    let notation = &ctx.an.notation;
    let entry = &notation.entries[e];
    let symbol = dlt_core::math::render(&entry.tex, false).unwrap_or_else(|_| format!("<code>{}</code>", esc(&entry.tex)));
    html! {
        div.card.card-symbol {
            div.card-kind { @if entry.global { "Symbol of the whole wiki" } @else { "Symbol" } }
            p.card-meaning {
                span.card-sym { (PreEscaped(symbol)) }
                " — "
                (PreEscaped(render_inline(ctx.vault, entry.note, &entry.meaning, ctx.prefix, notation)))
            }
            div.card-foot { "Declared in " (ctx.note_link(entry.note)) "." }
        }
    }
    .into_string()
}

/// The preview of a page that is planned but not written.
pub fn wanted_card(ctx: &Ctx, wanted: &Wanted) -> String {
    html! {
        div.card.card-wanted {
            div.card-kind { "Planned " (wanted.kind.label().to_lowercase()) ", not written yet" }
            div.card-title { (wanted.name) }
            @if let Some(gloss) = &wanted.gloss { p.card-summary { (gloss) } }
            div.card-foot {
                @if !wanted.listed_on.is_empty() {
                    "Listed on "
                    @for (k, &hub) in wanted.listed_on.iter().enumerate() {
                        @if k > 0 { ", " }
                        (ctx.note_link(hub))
                    }
                    ". "
                }
                "You can write it: see " (ctx.target_link("Contributing")) "."
            }
        }
    }
    .into_string()
}

/// Every declared symbol in one table: the wiki-wide ones, then those of single notes.
pub fn symbols(ctx: &Ctx) -> String {
    let notation = &ctx.an.notation;
    let formula = |tex: &str| PreEscaped(dlt_core::math::render(tex, false).unwrap_or_else(|_| format!("<code>{}</code>", esc(tex))));
    let meaning = |entry: &Entry| PreEscaped(render_inline(ctx.vault, entry.note, &entry.meaning, ctx.prefix, notation));
    let row = |e: usize, entry: &Entry| {
        let pages = notation.used_by[e].len();
        html! {
            tr {
                td.sym { (formula(&entry.tex)) }
                td { (meaning(entry)) }
                td.num { (pages) @if pages == 1 { " page" } @else { " pages" } }
            }
        }
    };
    // Wiki-wide symbols, under the note and the heading that declare them.
    let mut groups: Vec<(usize, &str, Vec<usize>)> = Vec::new();
    for (e, entry) in notation.global_entries() {
        match groups.last_mut() {
            Some((note, section, list)) if *note == entry.note && *section == entry.section => list.push(e),
            _ => groups.push((entry.note, &entry.section, vec![e])),
        }
    }
    // Symbols of single notes, by note.
    let mut locals: Vec<usize> = (0..ctx.vault.notes.len()).filter(|&i| !notation.local[i].is_empty()).collect();
    locals.sort_by_key(|&i| ctx.vault.notes[i].title.to_lowercase());

    let description = "Every symbol the wiki uses, what it stands for, where it is declared and how many pages use it.";
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Symbol index" }
                p.page-summary { (description) }
            }
            div.body {
                p {
                    "Every symbol in every formula of the wiki is declared, and the linter checks it. The rules are on "
                    (ctx.target_link("Notation")) "."
                }
                h2 id="wiki-wide" { "Symbols of the whole wiki" }
                p { "These mean the same thing on every page." }
                table.symbol-table {
                    thead { tr { th { "Symbol" } th { "Meaning" } th { "Used on" } } }
                    tbody {
                        @for (note, section, list) in &groups {
                            tr.group { th colspan="3" {
                                (ctx.note_link(*note))
                                @if !section.is_empty() { " · " (section) }
                            } }
                            @for &e in list { (row(e, &notation.entries[e])) }
                        }
                    }
                }
                h2 id="single-notes" { "Symbols of single notes" }
                p {
                    "Each is declared by the note named above it, and holds for that note and for the notes that build on it."
                }
                @if locals.is_empty() {
                    p { "No note declares a symbol of its own yet." }
                } @else {
                    table.symbol-table {
                        thead { tr { th { "Symbol" } th { "Meaning" } th { "Used on" } } }
                        tbody {
                            @for &i in &locals {
                                tr.group { th colspan="3" {
                                    (ctx.note_link(i))
                                    span.kind-tag { " " (ctx.vault.notes[i].statement_label()) }
                                } }
                                @for &e in &notation.local[i] { (row(e, &notation.entries[e])) }
                            }
                        }
                    }
                }
                h2 id="spellings" { "Spellings" }
                p { "Where LaTeX offers several ways to write the same thing, the wiki uses one. The linter rejects the others." }
                table.symbol-table {
                    thead { tr { th { "Not used" } th { "Written as" } th { "Why" } } }
                    tbody {
                        @for spelling in &notation.spellings {
                            tr {
                                td.sym { code { (spelling.bad) } }
                                td { (PreEscaped(render_inline(ctx.vault, spelling.note, &spelling.good, ctx.prefix, notation))) }
                                td { (spelling.reason) }
                            }
                        }
                    }
                }
            }
        }
    };
    layout(ctx, "Symbol index", description, main)
}

/// Every original contribution, newest first.
pub fn research(ctx: &Ctx) -> String {
    let mut originals: Vec<usize> = (0..ctx.vault.notes.len()).filter(|&i| ctx.vault.notes[i].is_original()).collect();
    originals.sort_by(|&a, &b| {
        let (a, b) = (&ctx.vault.notes[a], &ctx.vault.notes[b]);
        b.date
            .cmp(&a.date)
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    let description = "Definitions, conjectures, proofs, derivations and experiments first published in this wiki.";
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Original research" }
                p.page-summary { (description) }
            }
            div.body {
                p.notice {
                    "Nothing on this page has been peer reviewed. Each statement says how far it has been checked: "
                    "a draft has been checked by nobody but its author."
                }
                p {
                    "Original work is kept apart from the record of published results. Articles do not embed it; "
                    "they list it under “Research on this topic”. The rules for contributing are in "
                    (ctx.target_link("Contributing")) "."
                }
                @if originals.is_empty() {
                    p { "There are no original contributions yet." }
                } @else {
                    ul.page-list {
                        @for &i in &originals {
                            @let note = &ctx.vault.notes[i];
                            li {
                                span.kind-tag { (note.statement_label()) } " "
                                (ctx.note_link(i))
                                span.gloss { " — " (note.summary) }
                                span.where {
                                    @if let Some(author) = &note.author { (author) }
                                    @if let Some(date) = &note.date { ", " (date) }
                                    @if let Some(review) = &note.review { ". " (review_label(note, review)) }
                                    @if !note.linked("about").is_empty() {
                                        ". About "
                                        @for (k, link) in note.linked("about").iter().enumerate() {
                                            @if k > 0 { ", " }
                                            (ctx.target_link(&link.target))
                                        }
                                    }
                                    "."
                                }
                            }
                        }
                    }
                }
                h2 #experiments { "Experiments" }
                p {
                    "A statement can name an experiment: a computation that measures what the statement says. "
                    "The code is in the repository and is run again on every change, which is rejected if a number "
                    "is no longer what the statement says. An original empirical result must name one."
                }
                ul.page-list {
                    @for experiment in dlt_experiments::all() {
                        @let named_by: Vec<usize> = (0..ctx.vault.notes.len())
                            .filter(|&i| ctx.vault.notes[i].experiment.as_deref() == Some(experiment.id))
                            .collect();
                        li {
                            (PreEscaped(dlt_experiments::italics(experiment.title)))
                            span.where {
                                @if named_by.is_empty() { "No statement names it." } @else { "Behind " (ctx.note_list(&named_by)) "." }
                            }
                        }
                    }
                }
            }
        }
    };
    layout(ctx, "Original research", description, main)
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
