//! Page templates. The layout follows an encyclopedia article: sidebar, title, short
//! description, infobox, contents, body, references, "what links here", categories.

use maud::{DOCTYPE, Markup, PreEscaped, html};

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

use dlt_core::analyze::{Analysis, NavEntry, Wanted};
use dlt_core::bib::{self, Author, Name};
use dlt_core::config::{Config, built_pages, site_page};
use dlt_core::model::{CONJECTURE_STATUS_VALUES, LINK_PROPS, NoteType, REVIEW_VALUES, STATUS_VALUES, value_label};
use dlt_core::notation::Entry;
use dlt_core::render::{TocEntry, esc, note_href, render_inline, render_statement, wanted_href};
use dlt_core::vault::{Note, Vault, display_author};

use crate::front;
use crate::history::{Change, History, Moment};
use crate::known::{self, How, Topic};
use crate::pictures;
use dlt_figures::Figure;

pub struct Ctx<'a> {
    pub cfg: &'a Config,
    pub vault: &'a Vault,
    pub an: &'a Analysis,
    /// Path from the page being written back to the site root: "", "../" or "../../".
    pub prefix: &'a str,
    /// What the page adds to the addresses of the stylesheet, the script and the module, so
    /// that a browser fetches them again when they have changed.
    pub stamp: &'a str,
    /// Which commit changed which note, as far as git can say.
    pub history: &'a History,
    /// The graph of all pages, laid out once for every page that shows it.
    pub graph: &'a crate::graphs::Whole,
    /// What the pages read about the whole vault, worked out once for all of them.
    pub cache: &'a Cache,
}

/// What a page reads about the whole vault and that depends on nothing else: worked out when
/// the first page needs it, and kept for the other pages of the build. Worked out again for
/// each page, it made the build take time in the square of the number of notes.
#[derive(Default)]
pub struct Cache {
    topics: OnceLock<Vec<Topic>>,
    authors: OnceLock<Vec<Author>>,
    author_ids: OnceLock<HashMap<Name, String>>,
    statements: OnceLock<crate::conditions::Statements>,
}

impl<'a> Ctx<'a> {
    /// Every article with the results and conjectures on its subject: [`known::topics`].
    pub fn topics(&self) -> &'a [Topic] {
        self.cache.topics.get_or_init(|| known::topics(self.vault, self.an))
    }

    /// One ordering for the author index and for the links to it from papers.
    pub(crate) fn authors(&self) -> &'a [Author] {
        self.cache.authors.get_or_init(|| bib::authors(self.vault))
    }

    fn author_id(&self, name: &Name) -> &str {
        &self.cache.author_ids.get_or_init(|| author_ids(self.authors()))[name]
    }

    /// Every result and conjecture with what it holds under.
    pub(crate) fn statements(&self) -> &'a crate::conditions::Statements {
        self.cache
            .statements
            .get_or_init(|| crate::conditions::Statements::new(self.vault, self.an))
    }
}

/// What a page says about itself in its head.
pub struct Page<'a> {
    pub title: &'a str,
    pub description: &'a str,
    /// Its address from the root of the site, "" for the front page. A page without one, as
    /// the page for an address that does not exist, asks search engines to leave it out.
    pub path: Option<&'a str>,
    /// The note that the page shows, if it shows one.
    pub note: Option<usize>,
    /// Whether a search engine should list the page: see [`is_listed`] and [`UNLISTED`].
    pub listed: bool,
}

impl<'a> Page<'a> {
    pub fn of(title: &'a str, description: &'a str, path: &'a str) -> Page<'a> {
        Page {
            title,
            description,
            path: Some(path),
            note: None,
            listed: !UNLISTED.contains(&path),
        }
    }
}

/// The pages of the site that are for whoever works on it or is on it already, and that answer
/// nothing that somebody asks a search engine: they ask to be left out of its list, and the
/// sitemap does not name them. A crawler follows their links all the same.
pub const UNLISTED: [&str; 4] = ["checking/", "recent/", "search/", "wanted/"];

/// A statement with fewer words of its own than this is not offered to search engines yet.
const FEWEST_WORDS: usize = 60;

/// Whether a search engine should list the page of a note. A definition or a condition of one
/// sentence is worth a page to a reader who follows a link to it, and is less than somebody
/// who arrives from a search expects. Its page is offered once it says more. What counts is
/// what the note says itself: not the words it quotes from its source.
pub fn is_listed(note: &Note) -> bool {
    !note.kind.is_statement() || own_words(&note.body) >= FEWEST_WORDS
}

/// The words of a note outside its fenced blocks, with a formula as one word.
fn own_words(body: &str) -> usize {
    let mut fenced = false;
    let mut words = 0;
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        // Every second part of the line, cut at the dollar signs, is a formula.
        for (k, part) in line.split('$').enumerate() {
            words += if k % 2 == 1 { 1 } else { part.split_whitespace().count() };
        }
    }
    words
}

/// The longest title that search engines show whole, in characters. They cut what is longer,
/// and show the name of the site beside every title in any case.
const TITLE_SHOWN: usize = 65;

/// What stands in the title of the window: the name of the page, and after it the name of the
/// site where both have room.
fn window_title(cfg: &Config, named: &str) -> String {
    let whole = format!("{named} · {}", cfg.site_name());
    match whole.chars().count() <= TITLE_SHOWN {
        true => whole,
        false => named.to_string(),
    }
}

/// The mark of GitHub, for the link to the repository.
const GITHUB_MARK: &str = r#"<svg viewBox="0 0 16 16" width="22" height="22" aria-hidden="true" fill="currentColor"><path d="M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z"/></svg>"#;

impl Ctx<'_> {
    pub(crate) fn href(&self, i: usize) -> String {
        note_href(self.prefix, &self.vault.notes[i])
    }

    pub(crate) fn note_link(&self, i: usize) -> Markup {
        let note = &self.vault.notes[i];
        html! { a.wikilink href=(self.href(i)) { (emblem(note, "link-symbol")) (note.title) } }
    }

    /// A link by the title alone, without the symbol of a hub: for a list that names the same
    /// few notes on every line, where the symbols would be most of the page.
    pub(crate) fn plain_link(&self, i: usize) -> Markup {
        html! { a.wikilink href=(self.href(i)) { (self.vault.notes[i].title) } }
    }

    /// Link for a wikilink target that may or may not exist.
    pub(crate) fn target_link(&self, target: &str) -> Markup {
        match self.vault.resolve(target) {
            Some(i) => self.note_link(i),
            None => html! {
                a.wikilink.new href=(wanted_href(self.prefix, target)) title={ (target) " (not written yet)" } { (target) }
            },
        }
    }

    /// A paper as it is cited in running text, "Belkin et al. 2019".
    pub(crate) fn cite_link(&self, i: usize) -> Markup {
        let paper = &self.vault.notes[i];
        html! { a.wikilink.cite href=(self.href(i)) title=(paper.title) { (paper.cite) } }
    }

    /// Notes as a comma-separated line of links, in alphabetical order.
    pub(crate) fn note_list(&self, notes: &[usize]) -> Markup {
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
    pub(crate) fn described_list(&self, notes: &[usize]) -> Markup {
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

fn head(ctx: &Ctx, page: &Page) -> Markup {
    let pre = ctx.prefix;
    let cfg = ctx.cfg;
    // The stylesheet and the script are named with the stamp of this build, so that a browser
    // never shows the page with the ones it kept from an earlier build.
    let stamp = ctx.stamp;
    let (title, description) = (page.title, page.description);
    let note = page.note.map(|i| &ctx.vault.notes[i]);
    // The front page is named in full, for whoever meets it in a list of search results, and a
    // page of the wiki with its short name or its long one: what a reader searches for.
    let front = title == cfg.title;
    let searched = note.filter(|note| note.title == title).map(search_title);
    let named = if front {
        cfg.home_title.as_deref().unwrap_or(title)
    } else {
        searched.as_deref().unwrap_or(title)
    };
    // What a search engine, a link preview and a program need: where the page lives, what it
    // is, and where the same text is as Markdown.
    let address = page
        .path
        .filter(|_| !cfg.base_url.is_empty())
        .map(|path| format!("{}{path}", cfg.base_url));
    let markdown = note
        .map(|note| match note.kind {
            NoteType::Home => format!("{pre}home.md"),
            _ => format!("{pre}wiki/{}.md", note.slug),
        })
        // The pages of the site that have a Markdown file of their own.
        .or_else(|| (page.path == Some("open/")).then(|| format!("{pre}open.md")));
    let pack = note
        .filter(|note| crate::pack::has_pack(note))
        .map(|note| format!("{pre}{}", crate::pack::path(note)));
    let structured = address.as_deref().and_then(|address| structured(ctx, page, address));
    html! {
        head {
            meta charset="utf-8";
            meta name="viewport" content="width=device-width, initial-scale=1";
            title {
                @if front { (named) } @else { (window_title(cfg, named)) }
            }
            meta name="description" content=(description);
            @if !page.listed {
                meta name="robots" content="noindex";
            } @else {
                // A search engine may show the page with a picture as wide as its list.
                meta name="robots" content="max-image-preview:large";
            }
            @if let Some(address) = &address {
                link rel="canonical" href=(address);
                meta property="og:url" content=(address);
                @let picture = pictures::of_page(ctx, page);
                meta property="og:image" content={ (cfg.base_url) (picture.map_or_else(|| "assets/card.png".to_string(), pictures::path)) };
                meta property="og:image:width" content=(pictures::WIDTH);
                meta property="og:image:height" content=(pictures::HEIGHT);
                meta property="og:image:alt" content=(picture.map_or_else(|| cfg.site_name().to_string(), Figure::title_text));
            }
            meta property="og:site_name" content=(cfg.site_name());
            meta property="og:title" content=(named);
            meta property="og:description" content=(description);
            meta property="og:type" content=(if note.is_some_and(|note| note.kind != NoteType::Home) { "article" } else { "website" });
            meta name="twitter:card" content="summary_large_image";
            link rel="icon" type="image/svg+xml" href={ (pre) "assets/icon.svg" };
            link rel="icon" type="image/png" sizes="32x32" href={ (pre) "assets/icon-32.png" };
            // Search engines show an icon whose side is a multiple of 48 pixels.
            link rel="icon" type="image/png" sizes="192x192" href={ (pre) "assets/icon-192.png" };
            link rel="apple-touch-icon" href={ (pre) "assets/icon-180.png" };
            link rel="manifest" href={ (pre) "site.webmanifest" };
            meta name="theme-color" content="#ffffff" media="(prefers-color-scheme: light)";
            meta name="theme-color" content="#101418" media="(prefers-color-scheme: dark)";
            @if let Some(markdown) = &markdown {
                link rel="alternate" type="text/markdown" title="This page as Markdown" href=(markdown);
            }
            @if let Some(pack) = &pack {
                link rel="alternate" type="text/markdown" title="This page with everything it depends on" href=(pack);
            }
            link rel="alternate" type="application/atom+xml" title={ (cfg.title) ": recent changes" } href={ (pre) "feed.xml" };
            @if !cfg.base_url.is_empty() {
                link rel="search" type="application/opensearchdescription+xml" title=(cfg.title) href={ (pre) "opensearch.xml" };
            }
            @if let Some(structured) = &structured {
                script type="application/ld+json" { (PreEscaped(structured)) }
            }
            link rel="stylesheet" href={ (pre) "assets/katex/katex.min.css?v=" (stamp) };
            link rel="stylesheet" href={ (pre) "assets/style.css?v=" (stamp) };
            script defer src={ (pre) "assets/site.js?v=" (stamp) } {}
        }
    }
}

/// A page that fills the window: a figure, or the graph. In place of the sidebar it has a
/// narrow bar with the way back, so that what it shows has all the room. `back` is the page
/// to go back to and its name, `tools` stands at the end of the bar, and `main` is the
/// `main` element with the id `content`.
pub fn view(ctx: &Ctx, page: &Page, back: (&str, &str), tools: Markup, main: Markup) -> String {
    let pre = ctx.prefix;
    let home = if pre.is_empty() { "./" } else { pre };
    html! {
        (DOCTYPE)
        html lang="en" {
            (head(ctx, page))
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

pub fn layout(ctx: &Ctx, page: &Page, main: Markup) -> String {
    let pre = ctx.prefix;
    let home = if pre.is_empty() { "./" } else { pre };
    let cfg = ctx.cfg;
    // The sidebar is on every page, so what it weighs is multiplied by the number of pages.
    // Most pages are statements and papers, and a reader comes to one for what it says: there
    // the sidebar is its names alone. Articles, hubs and the site's own pages show the hubs
    // with their symbols. No entry carries a tooltip: the preview of a page says more.
    let plain = page.note.is_some_and(|i| {
        let kind = ctx.vault.notes[i].kind;
        kind.is_statement() || kind == NoteType::Paper
    });
    html! {
        (DOCTYPE)
        html lang="en" {
            (head(ctx, page))
            body data-prefix=(pre) data-stamp=(ctx.stamp) {
                a.skip href="#content" { "Skip to content" }
                header.topbar {
                    // On a narrow screen the name is not shown: the link keeps it for whoever hears the page.
                    a.brand href=(home) aria-label={ (cfg.title) ": front page" } {
                        span.brand-mark aria-hidden="true" { "∇" }
                        span.brand-text { (cfg.title) }
                    }
                    // Without the script the form leads to the page of results, which says
                    // where else every page is listed.
                    form.search role="search" autocomplete="off" action={ (pre) "search/" } {
                        input #search-input type="search" name="q" placeholder="Search the wiki" aria-label="Search the wiki"
                            title="Search the wiki (press / to come here)";
                        ul #search-results hidden {}
                    }
                    nav.topnav aria-label="About the wiki" {
                        @if let Some(i) = ctx.vault.resolve("Contributing") {
                            a.topnav-text href=(ctx.href(i)) { "Contribute" }
                        }
                        @if !cfg.repo_url.is_empty() {
                            a.topnav-icon href=(cfg.repo_url) title="The repository on GitHub" aria-label="The repository on GitHub" {
                                (PreEscaped(GITHUB_MARK))
                            }
                        }
                    }
                }
                div.shell {
                    nav.sidebar aria-label="Site" {
                        @for (section, items) in &ctx.an.nav {
                            div.nav-section {
                                h2 { (section) }
                                ul {
                                    @for item in items {
                                        @match item {
                                            NavEntry::Note(i) => {
                                                @let note = &ctx.vault.notes[*i];
                                                li { a href=(ctx.href(*i)) { @if !plain { (emblem(note, "nav-symbol")) } (note.title) } }
                                            }
                                            NavEntry::Page(page) => {
                                                li { a href={ (pre) (page.path) } { (page.title) } }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        // A site whose configuration names none of its own pages still shows them.
                        @if !ctx.an.nav.iter().flat_map(|(_, items)| items).any(|item| matches!(item, NavEntry::Page(_))) {
                            div.nav-section {
                                h2 { "The wiki" }
                                ul {
                                    @for page in built_pages(ctx.vault.hub_of(NoteType::OpenProblem).is_some()) {
                                        li { a href={ (pre) (page.path) } { (page.title) } }
                                    }
                                }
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
                    p.footer-data {
                        "For programs and language models: "
                        a href={ (pre) "llms.txt" } { "llms.txt" } " · "
                        a href={ (pre) "llms-full.txt" } { "the whole wiki as one text" } " · "
                        a href={ (pre) "graph.json" } { "graph.json" } " · "
                        a href={ (pre) "bibliography.bib" } { "BibTeX" } " · "
                        a href={ (pre) "sitemap.xml" } { "sitemap" } " · "
                        a href={ (pre) "feed.xml" } { "feed of changes" }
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
            @if crate::pack::has_pack(note) {
                li {
                    a href={ (ctx.prefix) (crate::pack::path(note)) }
                        title="This page as one Markdown file with everything it depends on: its statements written out, what they rest on, the symbols and the references. For a language model, or for reading without the site." {
                        "Context"
                    }
                }
            }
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
            @if let Some(family) = note.family {
                span.badge.badge-family title="The family of the catalogue that it is an entry of" { (family.one) }
            }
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

fn review_notice(ctx: &Ctx, i: usize) -> Markup {
    let note = &ctx.vault.notes[i];
    // A draft article is checked statement by statement: it says how far that has come.
    let shown: Vec<usize> = ctx.an.embeds[i]
        .iter()
        .copied()
        .filter(|&s| ctx.vault.notes[s].kind.is_statement())
        .collect();
    if !note.kind.is_statement() && note.review.as_deref() == Some("draft") && !shown.is_empty() {
        let checked = shown.iter().filter(|&&s| ctx.vault.notes[s].is_checked()).count();
        return html! {
            p.notice {
                "This page is a draft. Of the " (counted(shown.len(), "statement", "statements")) " it shows, "
                @match checked {
                    0 => "none has",
                    1 => "one has",
                    _ => { (checked) " have" },
                }
                " been compared with " @if shown.len() == 1 { "its source" } @else { "their sources" }
                " by somebody other than " @if shown.len() == 1 { "its writer" } @else { "their writers" }
                ", and each says so itself. The text around them has not been checked. "
                a href={ (ctx.prefix) "checking/" } { "What has been checked" } "."
            }
        };
    }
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
pub fn moved(cfg: &Config, title: &str, slug: &str) -> String {
    moved_to(cfg, title, &format!("../{slug}/"), &format!("wiki/{slug}/"))
}

/// A page that leads to the address `to`, relative to its own, where what it showed now is;
/// `path` is the same address from the root of the site.
///
/// The host answers with no redirect of its own, so the page says it in the way that search
/// engines read as a permanent one: a refresh after no time at all, with the full address of
/// the page as the canonical one. It does not ask to be left out of their lists: a page that
/// does is dropped, and what the links to the old address were worth is dropped with it.
fn moved_to(cfg: &Config, title: &str, to: &str, path: &str) -> String {
    let address = match cfg.base_url.as_str() {
        "" => to.to_string(),
        base => format!("{base}{path}"),
    };
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                title { (title) }
                link rel="canonical" href=(address);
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
                    dd { (author_links(ctx, note)) }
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
        // What the properties of an entry's family name, the box shows with them.
        let shown_below = prop.key == "built-from";
        let derived: Vec<usize> = ctx
            .an
            .outgoing(i, prop.key)
            .into_iter()
            .filter(|to| !declared_ids.contains(to) && !shown_below)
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
    // Below the prerequisites, what they rest on in turn, in an order to read it in, where
    // that is more than the prerequisites themselves.
    let path = dlt_core::analyze::reading_path(ctx.vault, i);
    let direct: Vec<usize> = note
        .linked("prerequisites")
        .iter()
        .filter_map(|l| ctx.vault.resolve(&l.target))
        .collect();
    if path.iter().any(|n| !direct.contains(n)) {
        let at = rows
            .iter()
            .position(|(label, _)| *label == "Prerequisites")
            .map_or(rows.len(), |k| k + 1);
        rows.insert(
            at,
            (
                "Reading path",
                html! {
                    @for (k, &n) in path.iter().enumerate() {
                        @if k > 0 { " → " }
                        (ctx.note_link(n))
                    }
                },
            ),
        );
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
                @if let Some(kind) = &note.definition_kind {
                    dt { "Defines" }
                    dd { (dlt_core::model::definition_kind_about(kind)) }
                }
                @if note.is_condition() {
                    dt { "Part of the setup" }
                    dd { (axes_in_words(&note.axes)) }
                }
                @if let Some(family) = note.family {
                    dt { "In the catalogue" }
                    dd { a href={ (ctx.prefix) (crate::catalogue::family_path(family)) } { (family.label) } }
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
            (crate::catalogue::infobox_rows(ctx, i))
        }
    }
}

/// Parts of a setup as they read in a sentence: "the data, the target".
fn axes_in_words(axes: &[dlt_core::model::Axis]) -> String {
    axes.iter().map(|axis| format!("the {}", axis.key())).collect::<Vec<_>>().join(", ")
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

/// The symbol of a hub, as an emblem beside its name. Nothing for a note that has none.
fn emblem(note: &Note, class: &str) -> Markup {
    match note.symbol.as_deref().and_then(|tex| dlt_core::math::render_emblem(tex).ok()) {
        Some(drawn) => html! { span class={ "hub-symbol " (class) } aria-hidden="true" { (PreEscaped(drawn)) } },
        None => html! {},
    }
}

/// The article that shows a statement, for the way to its page: the first of those that embed
/// it, by title. Nothing for a statement that no article shows.
fn shown_on(ctx: &Ctx, i: usize) -> Option<usize> {
    let notes = &ctx.vault.notes;
    ctx.an.embedded_in[i]
        .iter()
        .copied()
        .filter(|&n| notes[n].kind.is_knowledge())
        .min_by_key(|&n| notes[n].title.to_lowercase())
}

/// The hub that an article names first as its home.
fn first_hub(ctx: &Ctx, i: usize) -> Option<usize> {
    ctx.vault.resolve(&ctx.vault.notes[i].linked("home").first()?.target)
}

/// The pages between the front page and the page of a note, from the outermost, each with its
/// name and its address from the root of the site. An article is under its first hub, a
/// statement under the article that shows it, a paper in the bibliography, and a statement
/// that no article shows in the list of its type.
fn trail(ctx: &Ctx, i: usize) -> Vec<(String, String)> {
    let note = &ctx.vault.notes[i];
    let page = |n: usize| (ctx.vault.notes[n].title.clone(), format!("wiki/{}/", ctx.vault.notes[n].slug));
    let above = |n: usize| first_hub(ctx, n).map(page).into_iter().collect::<Vec<_>>();
    match note.kind {
        NoteType::Paper => site_page("bibliography")
            .map(|page| (page.title.to_string(), page.path.to_string()))
            .into_iter()
            .collect(),
        kind if kind.is_statement() => match shown_on(ctx, i) {
            Some(article) => {
                let mut trail = above(article);
                trail.push(page(article));
                trail
            }
            None => vec![(note.kind.plural().to_string(), format!("all/{}/", note.kind.key()))],
        },
        _ => above(i),
    }
}

/// Where a page belongs, above its title: every hub of an article, and for a statement or a
/// paper the way to it from the front page.
fn crumbs(ctx: &Ctx, i: usize) -> Markup {
    let note = &ctx.vault.notes[i];
    let homes = note.linked("home");
    if !homes.is_empty() {
        return html! {
            nav.crumbs aria-label="Part of" {
                @for link in homes { (ctx.target_link(&link.target)) }
            }
        };
    }
    if !note.kind.is_statement() && note.kind != NoteType::Paper {
        return html! {};
    }
    html! {
        nav.crumbs.trail aria-label="Part of" {
            @for (name, path) in &trail(ctx, i) { a href={ (ctx.prefix) (path) } { (name) } }
        }
    }
}

/// When the page was last changed, and by what.
fn last_changed(ctx: &Ctx, note: &Note) -> Markup {
    let Some(commit) = ctx.history.last_change(&note.display_path) else {
        return html! {};
    };
    let when = Moment::of(commit.time);
    html! {
        p.page-changed {
            "Last changed on "
            time datetime=(when.iso()) { (when.date()) }
            " by " (commit.author) ": “" (commit.subject) "”. "
            a href={ (ctx.prefix) "recent/" } { "Recent changes" }
        }
    }
}

/// A note's name without what tells it apart from a page of the same name, as "(definition)".
fn bare(name: &str) -> &str {
    match name.trim_end().strip_suffix(')').and_then(|rest| rest.rsplit_once(" (")) {
        Some((name, _)) if !name.is_empty() => name,
        _ => name.trim(),
    }
}

/// A name as letters and digits alone, in lower case: two names that differ only in their
/// spelling of spaces, hyphens and capitals are one.
fn squashed(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// A short name of capitals, as NTK, SGD or GPT-4: one word of at most ten characters, two of
/// them capitals.
fn is_abbreviation(name: &str) -> bool {
    !name.contains(char::is_whitespace) && name.chars().count() <= 10 && name.chars().filter(|c| c.is_uppercase()).count() >= 2
}

/// The other names of a note that a reader might search for: its aliases, each without its
/// qualifier, leaving out those that only spell its name another way. A paper's aliases are
/// citation keys, and those of a result or a conjecture its earlier wordings: both are left out.
pub(crate) fn other_names(note: &Note) -> Vec<String> {
    if matches!(note.kind, NoteType::Paper | NoteType::Result | NoteType::Conjecture) {
        return Vec::new();
    }
    let mut seen = vec![squashed(bare(&note.title))];
    let mut names = Vec::new();
    for alias in &note.aliases {
        let name = bare(alias);
        let key = squashed(name);
        let plural = |a: &str, b: &str| a.strip_suffix('s') == Some(b) || b.strip_suffix('s') == Some(a);
        if key.is_empty() || seen.iter().any(|known| *known == key || plural(known, &key)) {
            continue;
        }
        seen.push(key);
        names.push(name.to_string());
    }
    names
}

/// The name of a page as a search engine shows it: its title, with its abbreviation after it
/// ("Neural tangent kernel (NTK)"), or, when the title is the abbreviation, with what it stands
/// for ("RoPE (Rotary position embedding)"). A title with a qualifier of its own stays as it is.
///
/// A paper is named as it is cited, "Reconciling ... (Belkin et al. 2019)": the page is about
/// the paper and is not the paper. A hub, whose title is a word or two that stand for a subject
/// inside the wiki, goes by the other name that says the subject in full, if it has one:
/// "Open problems in deep learning theory".
pub(crate) fn search_title(note: &Note) -> String {
    let title = note.title.as_str();
    match note.kind {
        NoteType::Paper if !note.cite.is_empty() => return format!("{title} ({})", note.cite),
        NoteType::Hub => {
            let start = title.to_lowercase();
            let full = note
                .aliases
                .iter()
                .find(|name| name.to_lowercase().starts_with(&start) && name.len() > title.len() + 1);
            return full.map_or(title, String::as_str).to_string();
        }
        _ => {}
    }
    if bare(title) != title.trim() {
        return title.to_string();
    }
    let others = other_names(note);
    let lower = title.to_lowercase();
    let short = others.iter().find(|name| is_abbreviation(name) && !title.contains(name.as_str()));
    let long = || {
        others
            .iter()
            .find(|name| is_abbreviation(title) && name.contains(' ') && !name.to_lowercase().contains(&lower))
    };
    match short.or_else(long) {
        Some(other) => format!("{title} ({other})"),
        None => title.to_string(),
    }
}

/// Where the papers behind a page can be read: the address that identifies each.
fn paper_addresses(ctx: &Ctx, papers: impl IntoIterator<Item = usize>) -> Vec<String> {
    papers
        .into_iter()
        .filter_map(|p| {
            let paper = &ctx.vault.notes[p];
            match (&paper.arxiv, &paper.doi) {
                (Some(id), _) => Some(format!("https://arxiv.org/abs/{id}")),
                (None, Some(doi)) => Some(format!("https://doi.org/{doi}")),
                (None, None) => paper.url.clone(),
            }
        })
        .collect()
}

/// The page of the site above another one, by their addresses: "figures/" above "figures/x/".
fn site_trail(path: &str) -> Vec<(String, String)> {
    let above = path.trim_end_matches('/').rsplit_once('/').map(|(above, _)| format!("{above}/"));
    dlt_core::config::SITE_PAGES
        .iter()
        .filter(|page| above.as_deref() == Some(page.path))
        .map(|page| (page.title.to_string(), page.path.to_string()))
        .collect()
}

/// What the head of a page tells search engines and programs about it, as JSON-LD: what the
/// page is, and the way to it from the front page.
fn structured(ctx: &Ctx, page: &Page, address: &str) -> Option<String> {
    let cfg = ctx.cfg;
    let base = &cfg.base_url;
    let path = page.path?;
    let (data, trail) = match page.note {
        Some(i) => (note_data(ctx, i, address), trail(ctx, i)),
        None => {
            // The pages that the site builds itself are lists, but for the figures.
            let kind = if path.starts_with("figures/") && path != "figures/" {
                "WebPage"
            } else {
                "CollectionPage"
            };
            let mut data = serde_json::json!({
                "@context": "https://schema.org",
                "@type": kind,
                "name": page.title,
                "description": page.description,
                "url": address,
                "isPartOf": { "@type": "WebSite", "name": cfg.site_name(), "url": base },
            });
            if let Some(figure) = pictures::of_page(ctx, page) {
                data["primaryImageOfPage"] = pictures::data(cfg, figure);
            }
            (data, site_trail(path))
        }
    };
    let mut graph = vec![data];
    if path == "graph/" {
        graph.push(dataset(cfg));
    }
    if !path.is_empty() {
        let mut steps = vec![serde_json::json!({ "@type": "ListItem", "position": 1, "name": cfg.site_name(), "item": base })];
        for (name, path) in &trail {
            steps.push(
                serde_json::json!({ "@type": "ListItem", "position": steps.len() + 1, "name": name, "item": format!("{base}{path}") }),
            );
        }
        // The last step is the page itself, whose address the page has said already.
        steps.push(serde_json::json!({ "@type": "ListItem", "position": steps.len() + 1, "name": page.title }));
        graph.push(serde_json::json!({ "@context": "https://schema.org", "@type": "BreadcrumbList", "itemListElement": steps }));
    }
    let text = if graph.len() == 1 {
        graph.remove(0).to_string()
    } else {
        serde_json::Value::Array(graph).to_string()
    };
    // Inside a script element, "</" would end it.
    Some(text.replace("</", "<\\/"))
}

/// The page of a note as data.
fn note_data(ctx: &Ctx, i: usize, address: &str) -> serde_json::Value {
    let cfg = ctx.cfg;
    let base = &cfg.base_url;
    let note = &ctx.vault.notes[i];
    // Who publishes the wiki, with the icon that search engines show beside it.
    let publisher = || {
        serde_json::json!({
            "@type": "Organization",
            "name": cfg.site_name(),
            "url": base,
            "logo": { "@type": "ImageObject", "url": format!("{base}assets/icon-192.png") },
        })
    };
    let host = base.split("://").nth(1).unwrap_or_default().trim_end_matches('/').to_lowercase();
    let mut data = match note.kind {
        // The names that the site goes by, the one to show first and the host's last.
        NoteType::Home => {
            let mut others = vec![cfg.title.clone(), host];
            others.retain(|name| name != cfg.site_name());
            serde_json::json!({
                "@type": "WebSite",
                "name": cfg.site_name(),
                "alternateName": others,
                "description": note.summary,
                "url": base,
                "publisher": publisher(),
            })
        }
        NoteType::Hub => serde_json::json!({ "@type": "CollectionPage", "name": note.title }),
        NoteType::Paper => {
            let mut same: Vec<String> = Vec::new();
            if let Some(id) = &note.arxiv {
                same.push(format!("https://arxiv.org/abs/{id}"));
            }
            if let Some(doi) = &note.doi {
                same.push(format!("https://doi.org/{doi}"));
            }
            let authors: Vec<_> = note
                .authors
                .iter()
                .map(|author| serde_json::json!({ "@type": "Person", "name": display_author(author) }))
                .collect();
            let mut paper = serde_json::json!({ "@type": "ScholarlyArticle", "name": note.title, "author": authors, "sameAs": same });
            if let Some(year) = note.year {
                paper["datePublished"] = year.to_string().into();
            }
            serde_json::json!({ "@type": "WebPage", "name": note.title, "about": paper })
        }
        kind if kind.is_knowledge() => {
            let author = serde_json::json!({ "@type": "Organization", "name": cfg.site_name(), "url": base });
            serde_json::json!({ "@type": "Article", "headline": note.title, "author": author, "publisher": publisher() })
        }
        // The page of a definition is about the term that it defines.
        NoteType::Definition => {
            let mut term = serde_json::json!({ "@type": "DefinedTerm", "name": bare(&note.title), "description": note.summary });
            if site_page("all").is_some() {
                term["inDefinedTermSet"] = format!("{base}all/{}/", note.kind.key()).into();
            }
            serde_json::json!({ "@type": "WebPage", "name": note.title, "mainEntity": term })
        }
        _ => serde_json::json!({ "@type": "WebPage", "name": note.title }),
    };
    data["@context"] = "https://schema.org".into();
    data["inLanguage"] = "en".into();
    if note.kind == NoteType::Home {
        return data;
    }
    data["description"] = note.summary.clone().into();
    data["url"] = address.into();
    data["isPartOf"] = serde_json::json!({ "@type": "WebSite", "name": cfg.site_name(), "url": base });
    data["license"] = LICENSE.into();
    data["image"] = match pictures::of_note(ctx, i) {
        Some(figure) => pictures::data(cfg, figure),
        None => format!("{base}assets/card.png").into(),
    };
    let others = other_names(note);
    if !others.is_empty() {
        data["alternateName"] = others.into();
    }
    // What the page rests on: the papers that an article cites, and the source of a statement.
    let papers = match note.kind {
        kind if kind.is_knowledge() => paper_addresses(ctx, ctx.an.cites[i].iter().copied()),
        _ => paper_addresses(ctx, note.linked("source").iter().filter_map(|link| ctx.vault.resolve(&link.target))),
    };
    if !papers.is_empty() {
        data["citation"] = papers.into();
    }
    if let Some(commit) = ctx.history.first_change(&note.display_path) {
        data["datePublished"] = Moment::of(commit.time).iso().into();
    }
    if let Some(time) = changed(ctx.vault, ctx.an, ctx.history, i) {
        data["dateModified"] = Moment::of(time).iso().into();
    }
    data
}

/// The licence of the text and the figures of the wiki (`LICENSE-CONTENT`).
pub(crate) const LICENSE: &str = "https://creativecommons.org/licenses/by/4.0/";

/// The wiki as a set of data, for the search engines of datasets: what the files for programs
/// hold and where they are.
fn dataset(cfg: &Config) -> serde_json::Value {
    let base = &cfg.base_url;
    let file = |name: &str, format: &str, what: &str| serde_json::json!({ "@type": "DataDownload", "name": what, "encodingFormat": format, "contentUrl": format!("{base}{name}") });
    let maker = serde_json::json!({ "@type": "Organization", "name": cfg.site_name(), "url": base });
    let mut data = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "Dataset",
        "name": format!("{}: graph of statements, papers and open problems", cfg.site_name()),
        "description": format!(
            "{} The data hold every page of the wiki and the typed links between them: definitions, assumptions, \
             theorems, empirical findings and conjectures, each with its source paper, the conditions it holds under, \
             what it supports, contradicts or implies, and how far it has been checked; the open problems; and the \
             bibliography.",
            cfg.tagline
        ).trim(),
        "url": format!("{base}graph/"),
        "license": LICENSE,
        "isAccessibleForFree": true,
        "creator": maker,
        "distribution": [
            file("graph.json", "application/json", "Pages, typed links and symbols"),
            file("llms-full.txt", "text/markdown", "The text of every page"),
            file("bibliography.bib", "application/x-bibtex", "Every cited paper"),
            file("open.json", "application/json", "Open problems and conjectures"),
        ],
    });
    if let Some(doi) = &cfg.doi {
        data["identifier"] = format!("https://doi.org/{doi}").into();
    }
    if !cfg.repo_url.is_empty() {
        data["sameAs"] = cfg.repo_url.clone().into();
    }
    data
}

/// When what the page of a note shows was last changed, in seconds since 1970: the note, or a
/// statement that it shows.
pub(crate) fn changed(vault: &Vault, an: &Analysis, history: &History, i: usize) -> Option<i64> {
    let own = history.last_change(&vault.notes[i].display_path)?.time;
    let shown = shown_in(vault, an, i);
    let others = shown.iter().filter_map(|note| history.last_change(&note.display_path));
    Some(others.map(|commit| commit.time).max().map_or(own, |time| time.max(own)))
}

/// The newest changes to the wiki: for each commit, the pages it added, edited, renamed or
/// removed. The history is git's, as it was when the site was built.
pub fn recent(ctx: &Ctx) -> String {
    /// How many commits the page shows, and how many pages of one kind a commit names before
    /// the rest is folded away.
    const COMMITS: usize = 150;
    const NAMED: usize = 12;
    let description = "Which pages were written or edited last, and by whom, from the history of the repository. Times are in UTC.";
    let history = ctx.history;
    let cfg = ctx.cfg;
    let by_path: BTreeMap<&str, usize> = ctx
        .vault
        .notes
        .iter()
        .enumerate()
        .map(|(i, note)| (note.display_path.as_str(), i))
        .collect();
    // A file as the page it is now, or as the name it had.
    let name_of = |path: &str| path.rsplit('/').next().unwrap_or(path).trim_end_matches(".md").to_string();
    let shown = |path: &str| -> Markup {
        match by_path.get(path) {
            Some(&i) if ctx.vault.notes[i].kind == NoteType::Paper => ctx.cite_link(i),
            Some(&i) if ctx.vault.notes[i].kind == NoteType::Home => html! { a.wikilink href=(ctx.prefix) { "Front page" } },
            Some(&i) => ctx.note_link(i),
            None => html! { span.change-gone { (name_of(path)) } },
        }
    };
    let listed = |items: &[Markup]| -> Markup {
        html! {
            @for (k, item) in items.iter().take(NAMED).enumerate() {
                @if k > 0 { ", " }
                (item)
            }
            @if items.len() > NAMED {
                details.change-more {
                    summary { "and " (items.len() - NAMED) " more" }
                    @for (k, item) in items.iter().skip(NAMED).enumerate() {
                        @if k > 0 { ", " }
                        (item)
                    }
                }
            }
        }
    };
    // The commits of each day, newest day first.
    let mut days: Vec<(String, Vec<&crate::history::Commit>)> = Vec::new();
    for commit in history.commits.iter().take(COMMITS) {
        let day = Moment::of(commit.time).date();
        match days.last_mut() {
            Some((last, commits)) if *last == day => commits.push(commit),
            _ => days.push((day, vec![commit])),
        }
    }
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Recent changes" }
                p.page-summary { (description) }
            }
            @if history.is_empty() {
                p.notice { "This build of the site could not read the history of the repository, so there is nothing to list." }
            } @else if !history.complete {
                p.notice { "This build saw only the newest commits of the repository. Older changes are missing from the list." }
            }
            @for (day, commits) in &days {
                section.changes {
                    h2 { (day) }
                    ul.change-list {
                        @for commit in commits {
                            @let when = Moment::of(commit.time);
                            @let of = |wanted: fn(&Change) -> bool| -> Vec<Markup> {
                                commit.files.iter().filter(|(_, change)| wanted(change)).map(|(path, change)| match change {
                                    Change::Renamed(from) => html! { (shown(path)) " (was “" (name_of(from)) "”)" },
                                    _ => shown(path),
                                }).collect()
                            };
                            @let kinds = [
                                ("New", "new", of(|change| *change == Change::Added)),
                                ("Edited", "edited", of(|change| *change == Change::Edited)),
                                ("Renamed", "renamed", of(|change| matches!(change, Change::Renamed(_)))),
                                ("Removed", "removed", of(|change| *change == Change::Removed)),
                            ];
                            li.change {
                                div.change-head {
                                    time.change-time datetime=(when.iso()) { (when.clock()) }
                                    span.change-subject { (commit.subject) }
                                    span.change-by { (commit.author) }
                                    @if !cfg.repo_url.is_empty() {
                                        a.change-id href={ (cfg.repo_url) "/commit/" (commit.id) } title="This change on GitHub" {
                                            (commit.id.chars().take(7).collect::<String>())
                                        }
                                    }
                                }
                                @for (label, class, items) in &kinds {
                                    @if !items.is_empty() {
                                        // Not a paragraph: a paragraph cannot hold the fold of a long list.
                                        div.change-pages {
                                            span class={ "change-kind change-" (class) } { (label) }
                                            " "
                                            (listed(items))
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            @if !history.is_empty() && !cfg.repo_url.is_empty() {
                p.change-all {
                    @if history.commits.len() > COMMITS { "These are the newest " (COMMITS) " changes. " }
                    a.external href={ (cfg.repo_url) "/commits/" (cfg.branch) "/" (cfg.vault) } { "The whole history on GitHub" }
                }
            }
        }
    };
    layout(ctx, &Page::of("Recent changes", description, "recent/"), main)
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
pub(crate) fn counted(count: usize, one: &str, many: &str) -> String {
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
    // What a hub holds: the pages that name it as their home, and the planned pages it lists.
    let hub_of = |link: &str| -> Option<usize> {
        let href = link.split("href=\"").nth(1)?.split('"').next()?;
        (0..notes.len()).find(|&n| ctx.href(n) == href)
    };
    let holds = |link: &str| -> Option<String> {
        let hub = hub_of(link)?;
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
    let mut tools = vec![
        (
            "graph/",
            "Graph",
            "Every page and every link between two pages, to move through.".to_string(),
        ),
        ("known/", "What is known", {
            let count = known::count(ctx.vault, ctx.an);
            format!(
                "Each topic by the setting its results are stated in: what is proved, what is derived heuristically and what is only observed. {} of {} name their setting.",
                count.placed,
                counted(count.claims, "result", "results")
            )
        }),
        (
            "conditions/",
            "Conditions",
            site_page("conditions").map_or(String::new(), |page| page.about.to_string()),
        ),
        (
            "catalogue/",
            "Methods, models and data",
            site_page("catalogue").map_or(String::new(), |page| page.about.to_string()),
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
        ("checking/", "Checking", {
            let count = crate::checking::count(ctx.vault);
            format!(
                "{} of {} have been compared with their sources by somebody other than their writer. The others wait for it.",
                count.checked,
                counted(count.statements, "statement", "statements")
            )
        }),
        ("all/", "All pages", "Every page of the wiki, by type.".to_string()),
        (
            "recent/",
            "Recent changes",
            "Which pages were written or edited last, and by whom.".to_string(),
        ),
    ];
    // What is open is on the hub of the open problems, which the front page lists among the
    // ways in. A wiki without such a hub has a page for it.
    if ctx.vault.hub_of(NoteType::OpenProblem).is_none() {
        let front = front::front(ctx.vault, ctx.an);
        tools.insert(
            3,
            (
                "open/",
                "Open problems",
                format!(
                    "{} and {}, each with what states it precisely, what is known so far and what speaks for it.",
                    counted(front.problems.len(), "open problem", "open problems"),
                    counted(front.conjectures.len() + front.own.len(), "open conjecture", "open conjectures")
                ),
            ),
        );
    }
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
                                    @if let Some(hub) = hub_of(link) { (emblem(&notes[hub], "way-symbol")) }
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
    let page = Page {
        title: &ctx.cfg.title,
        description: &note.summary,
        path: Some(""),
        note: Some(i),
        listed: true,
    };
    layout(ctx, &page, main)
}

/// The notes that the page of a note shows in it: the statements it embeds, and those that
/// they embed in turn.
fn shown_in<'a>(vault: &'a Vault, an: &Analysis, i: usize) -> Vec<&'a Note> {
    let mut seen = BTreeSet::from([i]);
    let mut waiting = vec![i];
    let mut shown = Vec::new();
    while let Some(next) = waiting.pop() {
        for embed in &an.rendered[next].embeds {
            if seen.insert(embed.to) {
                shown.push(&vault.notes[embed.to]);
                waiting.push(embed.to);
            }
        }
    }
    shown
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

    // The hub that lists the open problems is the page of what is open.
    let body = match ctx.vault.hub_of(NoteType::OpenProblem) == Some(i) {
        true => open_hub_body(ctx, &rendered.html, &rendered.toc),
        false => with_contents(&rendered.html, &rendered.toc),
    };
    let main = html! {
        article {
            header.page-head {
                (tabs(ctx, note))
                (crumbs(ctx, i))
                h1.page-title { (emblem(note, "title-symbol")) (title) }
                p.page-summary { (note.summary) }
                @let others = other_names(note);
                @if !others.is_empty() {
                    p.page-names {
                        "Also called "
                        @for (n, name) in others.iter().enumerate() {
                            @if n > 0 { ", " }
                            em { (name) }
                        }
                        "."
                    }
                }
                @if note.kind != NoteType::Meta { (badges(note)) }
            }
            (review_notice(ctx, i))
            (infobox(ctx, i))
            div.body { (PreEscaped(body)) }
            (crate::catalogue::statements_section(ctx, i))
            (crate::conditions::setting_section(ctx, i))
            (crate::conditions::condition_section(ctx, i))
            (experiment(ctx, note))
            (explanations_section(ctx, i))
            (known_section(ctx, i))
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
            @if crate::cite::has_citation(note) {
                @let citation = crate::cite::citation(ctx.cfg, ctx.history, note, &shown_in(ctx.vault, ctx.an, i));
                details.bibtex.cite-page {
                    summary { "Cite this page" }
                    p { (citation.text) }
                    pre { code { (citation.bibtex) } }
                    p.cite-words {
                        @if citation.kept {
                            "The wiki changes. A citation names the version that you read, and the address after \"This version\" keeps the page as it was then. "
                        }
                        @if note.is_original() {
                            "This page is original work that has not been peer reviewed."
                        } @else {
                            "Where the page reports a result, cite the paper that it comes from as well: the page names it."
                        }
                    }
                }
            }
            @if !research.is_empty() {
                section.listing.research {
                    h2 #research { "Research on this topic" }
                    p.notice {
                        "Original contributions to this wiki. They have not been peer reviewed; each page says how far it has been checked."
                    }
                    @if research.iter().any(|&s| crate::research::topic_of(ctx.vault, s) == Some(i)) {
                        p {
                            "This is a line of work of its own: "
                            a href={ (ctx.prefix) "research/" (note.slug) "/" } { "its page" }
                            " has the results in the order in which they were written, with the setups they are stated in."
                        }
                    }
                    (ctx.described_list(&research))
                }
            }
            @if !cited.is_empty() && note.kind != NoteType::Paper {
                section.references {
                    @if rendered.toc.iter().any(|entry| entry.id == "references") {
                        // The note's own References section keeps its address.
                        h2 id="references--cited" { "Cited papers" }
                    } @else {
                        h2 #references { "References" }
                    }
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
                a href={ (ctx.prefix) "all/" (note.kind.key()) "/" } { (note.kind.plural()) }
                @for link in note.linked("home") { " · " (ctx.target_link(&link.target)) }
            }
            (last_changed(ctx, note))
        }
    };
    let path = format!("wiki/{}/", note.slug);
    let page = Page {
        title,
        description: &note.summary,
        path: Some(&path),
        note: Some(i),
        listed: is_listed(note),
    };
    layout(ctx, &page, main)
}

/// Keep the first destination of each old link. Distinct names can fold to the same
/// ASCII text, but we cannot assume they are the same person. A double hyphen cannot
/// occur in a name slug, so a suffix cannot take another author's original address.
fn author_ids(authors: &[Author]) -> HashMap<Name, String> {
    let mut counts = HashMap::new();
    let mut ids = HashMap::new();
    for author in authors {
        let name = &author.name;
        let base = name.slug();
        let count = counts.entry((name.index_page(), base.clone())).or_insert(0);
        *count += 1;
        let id = if base.is_empty() {
            format!("author--other-{count}")
        } else if *count == 1 {
            base
        } else {
            format!("{base}--{count}")
        };
        ids.insert(name.clone(), id);
    }
    ids
}

/// The authors of a paper, each linked to the page of the author index that lists them.
fn author_links(ctx: &Ctx, paper: &Note) -> Markup {
    html! {
        @for (k, author) in paper.authors.iter().enumerate() {
            @let name = Name::parse(author);
            @if k > 0 { ", " }
            a.author href={ (ctx.prefix) "authors/" (name.index_page()) "/#" (ctx.author_id(&name)) } { (name.full()) }
        }
    }
}

/// The lists of the site that hold every paper, author, note or statement grow with the wiki.
/// What keeps their pages small: an entry carries no markup that the next one repeats, a list
/// with a natural division (authors by letter, pages by type) has a page for each part, and a
/// list that is a queue shows its head.
///
/// An entry of the bibliography names at most this many authors. The paper's page names all.
const BIB_AUTHORS: usize = 8;
/// The page "Checking" lists at most this many statements that wait. `dlt unchecked` prints all.
const WAITING_SHOWN: usize = 500;
/// A list of at least this many entries is divided by initial letter.
const LETTERS_FROM: usize = 100;

/// What the search of the bibliography has to find in an entry and cannot read off it: the
/// authors that the entry does not name, and the words that it shows with accents, without
/// them (the script folds accents, and not letters such as "ø" and "ł").
fn bib_more(paper: &Note, named: usize) -> String {
    let mut more: Vec<String> = paper.authors[named..].iter().map(|a| bib::fold(&display_author(a))).collect();
    let shown = paper.authors[..named].iter().map(|a| display_author(a));
    for text in shown.chain([paper.title.clone(), paper.venue.clone().unwrap_or_default()]) {
        more.extend(text.split_whitespace().filter(|word| !word.is_ascii()).map(bib::fold));
    }
    more.join(" ")
}

/// Entries in the order of an index, by the initial letter of their key. What does not begin
/// with a letter is under "#".
fn by_initial<T>(entries: impl IntoIterator<Item = (String, T)>) -> Vec<(String, Vec<T>)> {
    let mut letters: Vec<(String, Vec<T>)> = Vec::new();
    for (key, entry) in entries {
        let letter = key
            .chars()
            .next()
            .filter(char::is_ascii_alphabetic)
            .map(|c| c.to_ascii_uppercase().to_string())
            .unwrap_or_else(|| "#".to_string());
        match letters.last_mut() {
            Some((last, group)) if *last == letter => group.push(entry),
            _ => letters.push((letter, vec![entry])),
        }
    }
    // What begins with no letter sorts before "a" or after "z", by its first character: it is
    // one group, at the end.
    let (mut letters, other): (Vec<_>, Vec<_>) = letters.into_iter().partition(|(letter, _)| letter != "#");
    let other: Vec<T> = other.into_iter().flat_map(|(_, group)| group).collect();
    if !other.is_empty() {
        letters.push(("#".to_string(), other));
    }
    letters
}

/// The anchor of a letter in a list that `by_initial` divides.
fn letter_anchor(letter: &str) -> String {
    match letter {
        "#" => "letter-other".to_string(),
        _ => format!("letter-{}", letter.to_lowercase()),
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
    let authors = ctx.authors().len();
    // On how many pages that are not statements each paper is cited.
    let mut cited_on = vec![0usize; vault.notes.len()];
    for i in (0..vault.notes.len()).filter(|&i| !vault.notes[i].kind.is_statement()) {
        for &paper in ctx.an.cites[i].iter().filter(|&&paper| paper != i) {
            cited_on[paper] += 1;
        }
    }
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
                        @let cited_on = cited_on[p];
                        @let mine: Vec<usize> = hubs.iter().copied().filter(|h| topics.get(&p).is_some_and(|set| set.contains(h))).collect();
                        @let first = paper.authors.first().map(|a| Name::parse(a).sort_key()).unwrap_or_default();
                        @let named = paper.authors.len().min(BIB_AUTHORS);
                        @let more = bib_more(paper, named);
                        li.bib-entry
                            id=(paper.name)
                            data-year=[paper.year]
                            data-author=(first)
                            data-topics=(mine.iter().map(|&h| vault.notes[h].slug.as_str()).collect::<Vec<_>>().join(" "))
                            data-more=[(!more.is_empty()).then_some(more)]
                        {
                            div.bib-ref {
                                @for (k, author) in paper.authors[..named].iter().enumerate() {
                                    @if k > 0 { ", " }
                                    (display_author(author))
                                }
                                @if paper.authors.len() > named { ", and " (paper.authors.len() - named) " more" }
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
                                @for &hub in &mine { " · " (ctx.plain_link(hub)) }
                            }
                        }
                    }
                }
                p.bib-empty #bib-empty hidden { "No paper matches. Clear the search or choose another year or topic." }
            }
        }
    };
    layout(ctx, &Page::of("Bibliography", summary, "bibliography/"), main)
}

/// The pages of the author index, each with its letter as the address has it, as the page
/// shows it, and its authors.
pub fn author_pages(authors: &[Author]) -> Vec<(String, String, Vec<&Author>)> {
    by_initial(authors.iter().map(|author| (author.name.sort_key(), author)))
        .into_iter()
        .map(|(letter, group)| (group[0].name.index_page(), letter, group))
        .collect()
}

/// The links from one page of the author index to the others; `here` is the page itself.
fn author_letters(ctx: &Ctx, pages: &[(String, String, Vec<&Author>)], here: Option<&str>) -> Markup {
    html! {
        nav.letters aria-label="Initial letters" {
            @for (page, letter, _) in pages {
                @if here == Some(page.as_str()) {
                    strong aria-current="page" { (letter) }
                } @else {
                    a href={ (ctx.prefix) "authors/" (page) "/" } { (letter) }
                }
                " "
            }
        }
    }
}

/// The author index: how many authors each letter has. The authors of a letter are on a page
/// of their own, so that no page grows with the whole bibliography.
pub fn authors(ctx: &Ctx, authors: &[Author]) -> String {
    let pages = author_pages(authors);
    let summary = "Everyone who wrote a paper that the wiki cites, by family name.";
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Authors" }
                p.page-summary { (summary) }
            }
            div.body {
                p {
                    (authors.len()) " authors, by the first letter of the family name. The papers are in the "
                    a href={ (ctx.prefix) "bibliography/" } { "bibliography" } ", which can be searched by author."
                }
                ul.page-list.letter-list {
                    @for (page, letter, group) in &pages {
                        li {
                            a href={ (ctx.prefix) "authors/" (page) "/" } { strong { (letter) } }
                            " " span.count { "(" (group.len()) ")" }
                            span.gloss {
                                " — " (group[0].name.inverted())
                                @if group.len() > 1 { " to " (group[group.len() - 1].name.inverted()) }
                            }
                        }
                    }
                }
            }
        }
    };
    layout(ctx, &Page::of("Authors", summary, "authors/"), main)
}

/// The authors whose family names begin with one letter, each with their papers.
pub fn authors_of_letter(ctx: &Ctx, authors: &[Author], page: &str) -> String {
    let pages = author_pages(authors);
    let Some((_, letter, group)) = pages.iter().find(|(key, _, _)| key == page) else {
        return String::new();
    };
    let title = match letter.as_str() {
        "#" => "Authors: other names".to_string(),
        _ => format!("Authors: {letter}"),
    };
    let summary = match letter.as_str() {
        "#" => "The authors of cited papers whose names do not begin with a letter.".to_string(),
        _ => format!("The authors of cited papers whose family names begin with {letter}, each with their papers."),
    };
    let main = html! {
        article {
            header.page-head {
                h1.page-title { (title) }
                p.page-summary { (summary) }
            }
            div.body {
                p {
                    (counted(group.len(), "author", "authors")) ". All letters are in the "
                    a href={ (ctx.prefix) "authors/" } { "author index" } "."
                }
                (author_letters(ctx, &pages, Some(page)))
                ul.page-list.author-list {
                    @for author in group {
                        li id=(ctx.author_id(&author.name)) {
                            span.author-name { (author.name.inverted()) }
                            ul {
                                @for &p in &author.papers {
                                    @let paper = &ctx.vault.notes[p];
                                    li { a.wikilink.cite href=(ctx.href(p)) { (paper.cite) } span.gloss { " — " (paper.title) } }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let path = format!("authors/{page}/");
    layout(ctx, &Page::of(&title, &summary, &path), main)
}

/// The whole bibliography as one BibTeX file, in the order of the citation keys.
pub fn bibtex_file(vault: &Vault) -> String {
    let mut papers = bib::papers(vault);
    papers.sort_by_key(|&p| vault.notes[p].name.clone());
    let entries: Vec<String> = papers.iter().map(|&p| bib::bibtex(&vault.notes[p])).collect();
    entries.join("\n")
}

/// The types of note that have pages, each with its notes by title. The front page is left out.
pub fn pages_by_kind(vault: &Vault) -> Vec<(NoteType, Vec<usize>)> {
    let mut groups: Vec<(NoteType, Vec<usize>)> = Vec::new();
    for kind in NoteType::ALL.into_iter().filter(|kind| *kind != NoteType::Home) {
        let mut notes: Vec<usize> = (0..vault.notes.len()).filter(|&i| vault.notes[i].kind == kind).collect();
        notes.sort_by_key(|&i| bib::fold(&vault.notes[i].title));
        if !notes.is_empty() {
            groups.push((kind, notes));
        }
    }
    groups
}

/// Every type of page with the number of its pages. The pages of a type are on a page of
/// their own, so that no page lists the whole wiki.
pub fn all_pages(ctx: &Ctx) -> String {
    let groups = pages_by_kind(ctx.vault);
    let total: usize = groups.iter().map(|(_, notes)| notes.len()).sum();
    let summary = "Every page in the wiki, by type.";
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "All pages" }
                p.page-summary { (summary) }
            }
            div.body {
                p {
                    (total) " pages of " (groups.len()) " types. The "
                    a href={ (ctx.prefix) "search/" } { "search" } " finds a page by its name or its text, and the "
                    a href={ (ctx.prefix) "graph/" } { "graph" } " shows how the pages are linked."
                }
                ul.page-list.kind-list {
                    @for (kind, notes) in &groups {
                        li id=(kind.key()) {
                            a href={ (ctx.prefix) "all/" (kind.key()) "/" } { strong { (kind.plural()) } }
                            " " span.count { "(" (notes.len()) ")" }
                            span.gloss { " — " (kind.about()) "." }
                        }
                    }
                }
            }
        }
    };
    layout(ctx, &Page::of("All pages", summary, "all/"), main)
}

/// The pages of one type by title, each with its summary.
pub fn all_of_kind(ctx: &Ctx, kind: NoteType, notes: &[usize]) -> String {
    let vault = ctx.vault;
    let title = format!("All {}", kind.plural().to_lowercase());
    let summary = format!("Every page of the type “{}”, by title. {}.", kind.label(), kind.about());
    let entry = |i: usize| {
        html! {
            li {
                @if kind == NoteType::Result { span.kind-tag { (vault.notes[i].statement_label()) } " " }
                (ctx.note_link(i))
                span.gloss { " — " (vault.notes[i].summary) }
            }
        }
    };
    let letters = by_initial(notes.iter().map(|&i| (bib::fold(&vault.notes[i].title), i)));
    let main = html! {
        article {
            header.page-head {
                h1.page-title { (title) }
                p.page-summary { (summary) }
            }
            div.body {
                p {
                    (counted(notes.len(), "page", "pages")) ". The other types are on "
                    a href={ (ctx.prefix) "all/" } { "All pages" } "."
                }
                @if notes.len() < LETTERS_FROM {
                    ul.page-list { @for &i in notes { (entry(i)) } }
                } @else {
                    nav.letters aria-label="Initial letters" {
                        @for (letter, _) in &letters { a href={ "#" (letter_anchor(letter)) } { (letter) } " " }
                    }
                    @for (letter, group) in &letters {
                        h2 id=(letter_anchor(letter)) { (letter) }
                        ul.page-list { @for &i in group { (entry(i)) } }
                    }
                }
            }
        }
    };
    let path = format!("all/{}/", kind.key());
    layout(ctx, &Page::of(&title, &summary, &path), main)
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
                            " " span.wanted-kind { (wanted_kind(w)) }
                            @if let Some(gloss) = &w.gloss { span.gloss { " — " (gloss) } }
                            span.where {
                                " Listed on "
                                @for (k, &hub) in w.listed_on.iter().enumerate() {
                                    @if k > 0 { ", " }
                                    (ctx.plain_link(hub))
                                }
                                @if !w.linked_from.is_empty() {
                                    "; linked from "
                                    @for (k, &from) in w.linked_from.iter().enumerate() {
                                        @if k > 0 { ", " }
                                        (ctx.plain_link(from))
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
    layout(ctx, &Page::of("Wanted pages", description, "wanted/"), main)
}

/// What has been checked and what waits: the count, and every statement with what a checker
/// wants to know of it.
pub fn checking(ctx: &Ctx) -> String {
    let notes = &ctx.vault.notes;
    let entries = crate::checking::statements(ctx.vault, ctx.an, ctx.history);
    let count = crate::checking::count(ctx.vault);
    let (checked, waiting): (Vec<_>, Vec<_>) = entries.iter().partition(|entry| notes[entry.note].is_checked());
    let description = "Which statements somebody other than their writer has compared with their sources, and which wait for it.";
    let source = |entry: &crate::checking::Entry| {
        html! {
            @if let Some(paper) = entry.source {
                a.wikilink.cite href=(ctx.href(paper)) title=(notes[paper].title) { (notes[paper].cite) }
                @if let Some(locator) = &notes[entry.note].locator { ", " (locator) }
            } @else if notes[entry.note].is_original() {
                "original"
            } @else {
                "—"
            }
        }
    };
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Checking" }
                p.page-summary { (description) }
            }
            div.body {
                p {
                    "The wiki has " (counted(count.statements, "statement", "statements"))
                    ": definitions, assumptions, results and conjectures. "
                    strong { (count.checked) } " of them "
                    @if count.checked == 1 { "has" } @else { "have" }
                    " been compared with " @if count.checked == 1 { "its source" } @else { "their sources" }
                    " by somebody other than " @if count.checked == 1 { "its writer" } @else { "their writers" } ". "
                    strong { (count.quoted) } " keep the words in which the source states them, and a check confirms on every change that the paper has those words."
                }
                p {
                    "A statement that nobody has checked may be wrong, and says so wherever it is shown. Checking one is a contribution of its own, "
                    "by a person or by a language model that did not write it: "
                    (ctx.target_link("Contributing")) " says how, under “Checking somebody else's page”. "
                    "The command " code { "dlt unchecked" } " prints this list."
                }
                h2 #waiting { "Waiting for a check" }
                @if waiting.is_empty() {
                    p { "Every statement has been checked." }
                } @else {
                    p {
                        "Those that the most pages show come first: a mistake in them is read the most often."
                        @if waiting.len() > WAITING_SHOWN {
                            " These are the first " (WAITING_SHOWN) " of " (waiting.len()) "; "
                            code { "dlt unchecked" } " prints all of them."
                        }
                    }
                    table.check-table {
                        thead { tr { th { "Statement" } th { "Source" } th { "Its words" } th.num { "Shown on" } th { "Written by" } } }
                        tbody {
                            @for entry in waiting.iter().take(WAITING_SHOWN) {
                                @let note = &notes[entry.note];
                                tr {
                                    td { span.kind-tag { (note.statement_label()) } " " (ctx.note_link(entry.note)) }
                                    td { (source(entry)) }
                                    td { @if entry.quoted { "kept" } @else { "—" } }
                                    td.num { (entry.shown_on) }
                                    td { @if entry.writers.is_empty() { "—" } @else { (entry.writers.join(", ")) } }
                                }
                            }
                        }
                    }
                }
                h2 #checked { "Checked" }
                @if checked.is_empty() {
                    p { "No statement has been checked yet." }
                } @else {
                    table.check-table {
                        thead { tr { th { "Statement" } th { "Source" } th { "Checked" } th { "Written by" } } }
                        tbody {
                            @for entry in &checked {
                                @let note = &notes[entry.note];
                                tr {
                                    td { span.kind-tag { (note.statement_label()) } " " (ctx.note_link(entry.note)) }
                                    td { (source(entry)) }
                                    td { (review_label(note, note.review.as_deref().unwrap_or_default())) }
                                    td { @if entry.writers.is_empty() { "—" } @else { (entry.writers.join(", ")) } }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    layout(ctx, &Page::of("Checking", description, "checking/"), main)
}

// ---- What is known ------------------------------------------------------------------------
// Tables of the results on a topic, by the setting they are stated in and by how they are
// known. An article has one for its own subject, a hub one for its articles, and the page
// "What is known" one for every article.

/// A statement in a cell of an article's table: its name, and the paper it is from.
fn known_entry(ctx: &Ctx, statement: usize) -> Markup {
    let note = &ctx.vault.notes[statement];
    let source = note.linked("source").first().and_then(|link| ctx.vault.resolve(&link.target));
    html! {
        (ctx.note_link(statement))
        @if let Some(paper) = source { " " span.known-source { "(" (ctx.cite_link(paper)) ")" } }
    }
}

/// The table of one article: a row for each setting, a column for each way of knowing.
fn known_table(ctx: &Ctx, topic: &Topic) -> Markup {
    // Nothing is said by a column of conjectures on a topic that has none.
    let columns: Vec<How> = How::ALL
        .into_iter()
        .filter(|&how| how != How::Conjectured || topic.has(how))
        .collect();
    html! {
        table.known-table {
            thead {
                tr {
                    th { "Setting" }
                    @for how in &columns { th class={ "how-" (how.key()) } { (how.heading()) } }
                }
            }
            tbody {
                @for row in &topic.rows() {
                    tr.unplaced[row.setting.is_none()] {
                        th scope="row" {
                            @match &row.setting {
                                Some(setting) => {
                                    (ctx.target_link(&setting.name))
                                    span.kind-tag { (setting.kind.label()) }
                                }
                                None => { "No setting named" }
                            }
                        }
                        @for &how in &columns {
                            td {
                                @if !row.cell(how).is_empty() {
                                    ul {
                                        @for &statement in row.cell(how) {
                                            li {
                                                (known_entry(ctx, statement))
                                                @if crate::conditions::stance(ctx.vault, statement, topic.note).excludes {
                                                    " " span.stance { "excludes it" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// How many statements a topic has in one setting, each number with how they are known. It
/// leads to the table of the topic.
fn known_counts(ctx: &Ctx, topic: &Topic, counts: [usize; 4]) -> Markup {
    html! {
        @if counts.iter().any(|&n| n > 0) {
            a.known-counts href={ (ctx.href(topic.note)) "#known" } {
                @for (how, &n) in How::ALL.iter().zip(&counts) {
                    @if n > 0 { span class={ "how how-" (how.key()) } { (n) " " (how.key()) } }
                }
            }
        }
    }
}

/// The table of several articles: a row for each, a column for each setting.
fn known_matrix(ctx: &Ctx, topics: &[&Topic]) -> Markup {
    let settings = known::settings_of(topics);
    let unplaced = topics
        .iter()
        .any(|topic| topic.claims.iter().any(|claim| claim.settings.is_empty()));
    html! {
        table.known-matrix {
            thead {
                tr {
                    th { "Topic" }
                    @for setting in &settings { th { (ctx.target_link(&setting.name)) } }
                    @if unplaced { th.unplaced { "No setting named" } }
                }
            }
            tbody {
                @for topic in topics {
                    tr {
                        th scope="row" { (ctx.note_link(topic.note)) }
                        @for setting in &settings { td { (known_counts(ctx, topic, known::counts(topic, Some(setting)))) } }
                        @if unplaced { td.unplaced { (known_counts(ctx, topic, known::counts(topic, None))) } }
                    }
                }
            }
        }
    }
}

/// What an empty cell says, which is less than it seems to.
const KNOWN_EMPTY: &str =
    "An empty cell means that the wiki holds no such statement. Somebody may have shown one and nobody has written it down here.";

/// On a phenomenon: its explanations, each with the results that speak for it and against it.
fn explanations_section(ctx: &Ctx, i: usize) -> Markup {
    if ctx.vault.notes[i].kind != NoteType::Phenomenon {
        return html! {};
    }
    let account = crate::explanations::account(ctx.vault, ctx.an, ctx.topics(), i);
    if account.explanations.is_empty() {
        return html! {};
    }
    let results = |list: &[usize]| {
        html! {
            @if list.is_empty() { span.none { "—" } } @else {
                ul {
                    @for &statement in list {
                        li {
                            (known_entry(ctx, statement))
                            @if let Some(how) = How::of(&ctx.vault.notes[statement]) {
                                " " span class={ "how how-" (how.key()) } { (how.key()) }
                            }
                            @if ctx.vault.notes[statement].is_original() { " " span.none { "(original, not peer reviewed)" } }
                        }
                    }
                }
            }
        }
    };
    html! {
        section.known {
            h2 #evidence { "Explanations and the evidence" }
            p.known-words {
                "The explanations of this phenomenon that the wiki holds as statements: a row for each, with the results that are evidence for it and those that cannot hold together with it. "
                "Explanations need not exclude each other. An empty cell means that the wiki records no such result: a conjecture with two empty cells is one to test."
            }
            table.known-table.front-table.evidence-table {
                thead {
                    tr { th { "Explanation" } th { "Supported by" } th { "Contradicted by" } }
                }
                tbody {
                    @for entry in &account.explanations {
                        tr {
                            th scope="row" {
                                (known_entry(ctx, entry.note))
                                @if ctx.vault.notes[entry.note].is_original() { " " span.none { "(original, not peer reviewed)" } }
                                span.front-topics { (ctx.vault.notes[entry.note].summary) }
                                span.front-topics.standing { (entry.standing.key()) }
                            }
                            td data-label="Supported by" { (results(&entry.supported_by)) }
                            td data-label="Contradicted by" { (results(&entry.contradicted_by)) }
                        }
                    }
                }
            }
            @if !account.silent.is_empty() {
                p.known-words {
                    @if account.silent.len() == 1 { "1 other result on this subject bears" }
                    @else { (account.silent.len()) " other results on this subject bear" }
                    " on none of these explanations, as far as the notes say. They are among the statements below."
                }
            }
        }
    }
}

/// On an article: the results on its subject, by setting and by how they are known. On a hub:
/// the same for each of its articles, in numbers.
fn known_section(ctx: &Ctx, i: usize) -> Markup {
    let note = &ctx.vault.notes[i];
    let topics = ctx.topics();
    if note.kind == NoteType::Hub {
        let here: Vec<&Topic> = topics
            .iter()
            .filter(|topic| {
                ctx.vault.notes[topic.note]
                    .linked("home")
                    .iter()
                    .any(|link| ctx.vault.resolve(&link.target) == Some(i))
            })
            .collect();
        if here.is_empty() {
            return html! {};
        }
        return html! {
            section.known {
                h2 #known { "What is known, and in which setting" }
                p.known-words {
                    "The results on each page of this list, by the model system or architecture they are stated for. "
                    "A number leads to the statements. " (KNOWN_EMPTY) " "
                    a href={ (ctx.prefix) "known/" } { "Every topic of the wiki" } "."
                }
                (known_matrix(ctx, &here))
            }
        };
    }
    let Some(topic) = topics.iter().find(|topic| topic.note == i) else {
        return html! {};
    };
    html! {
        section.known {
            h2 #known { "What is known, and in which setting" }
            p.known-words {
                "The results and open conjectures on this subject that the wiki holds: a row for each model system or architecture "
                "that they are stated for, a column for how they are known. " (KNOWN_EMPTY) " "
                a href={ (ctx.prefix) "known/" } { "Every topic of the wiki" } "."
            }
            (known_table(ctx, topic))
        }
        (crate::conditions::topic_section(ctx, topic))
    }
}

/// The page "What is known": every article that has results, by the setting they are stated
/// in, and the places where something is observed and nothing is proved.
pub fn known(ctx: &Ctx) -> String {
    let notes = &ctx.vault.notes;
    let topics = ctx.topics();
    let count = known::count(ctx.vault, ctx.an);
    let gaps = known::gaps(topics);
    let description = "Each topic by the setting its results are stated in: what is proved, what is derived heuristically, what is observed and what is conjectured.";
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "What is known" }
                p.page-summary { (description) }
            }
            div.body {
                p {
                    "A theorem of deep learning theory holds in a setting: a model system that can be solved, or an architecture. "
                    "An observation is made in one too. The tables below put the two side by side. Each row is a topic and each column a setting, "
                    "and a cell counts the statements that the wiki holds there by how they are known: "
                    span.how.how-proved { "proved" } ", " span.how.how-heuristic { "heuristic" } " (derived without a rigorous proof), "
                    span.how.how-empirical { "empirical" } " or " span.how.how-conjectured { "conjectured" } ". A number leads to the statements."
                }
                p {
                    (KNOWN_EMPTY) " The wiki holds " (counted(count.claims, "result or open conjecture", "results and open conjectures"))
                    " from the literature, and " strong { (count.placed) } " of them name the model system or the architecture they are stated for. "
                    "The others stand in the last column until somebody names it: " (ctx.target_link("Note types and properties"))
                    " says how. The command " code { "dlt known" } " prints these tables."
                }
                @for kind in NoteType::ALL {
                    @let here: Vec<&Topic> = topics.iter().filter(|topic| notes[topic.note].kind == kind).collect();
                    @if !here.is_empty() {
                        h2 id=(kind.key()) { (kind.plural()) }
                        (known_matrix(ctx, &here))
                    }
                }
                h2 #gaps { "Observed or conjectured, and not proved" }
                @if gaps.is_empty() {
                    p { "The wiki holds no setting in which a topic is observed or conjectured and neither proved nor derived." }
                } @else {
                    p {
                        "The settings in which the wiki holds an observation or a conjecture on a topic, and neither a proof nor a derivation. "
                        "Each is a place to look for an open problem, or for a result that the wiki lacks."
                    }
                    ul.known-gaps {
                        @for (topic, setting, statements) in &gaps {
                            li {
                                (ctx.note_link(*topic)) " in " (ctx.target_link(&setting.name)) ": "
                                @for (k, &statement) in statements.iter().enumerate() {
                                    @if k > 0 { "; " }
                                    span.kind-tag { (notes[statement].statement_label()) } " " (ctx.note_link(statement))
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    layout(ctx, &Page::of("What is known", description, "known/"), main)
}

// ---- Cards --------------------------------------------------------------------------------
// A card is the preview that a link or a symbol shows on hover. Each is a small file of its
// own, fetched when it is first needed. Its links are written relative to the site root, and
// the script that shows the card completes them for the page it is shown on.

/// The preview of a note: what it is, its summary, and for a statement the statement itself.
/// The most that the statement in a preview may weigh as HTML, in bytes. A statement of a few
/// lines with a few formulas is well under it.
const CARD_STATEMENT_MOST: usize = 6000;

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
    // A preview shows a statement in full if it is short enough to take in at a glance. A long
    // one is shown by its summary: a formula typeset is many times its source, and a preview is
    // a file of its own for every note.
    let statement = note
        .kind
        .is_statement()
        .then(|| render_statement(ctx.vault, i, ctx.prefix, &ctx.an.notation))
        .filter(|statement| statement.len() <= CARD_STATEMENT_MOST);
    html! {
        div.card {
            @if let Some(figure) = picture {
                span.card-image { (PreEscaped(crate::figures::still(figure, 168, 96))) }
            }
            (emblem(note, "card-emblem"))
            div.card-kind {
                (kind)
                @if let Some(paper) = source {
                    " · " (ctx.vault.notes[paper].cite)
                    @if let Some(locator) = &note.locator { ", " (locator) }
                }
                @if let Some(status) = status { " · " (status) }
            }
            a.card-title href=(ctx.href(i)) { (note.title) }
            @if let Some(statement) = &statement {
                div.card-body { (PreEscaped(statement)) }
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

/// What a planned page is going to be, in words: "phenomenon", "definition: activation function".
fn wanted_kind(wanted: &Wanted) -> String {
    let kind = wanted.kind.label().to_lowercase();
    match wanted.family.and_then(dlt_core::model::family) {
        Some(family) => format!("{kind}: {}", family.one.to_lowercase()),
        None => kind,
    }
}

/// The preview of a page that is planned but not written.
pub fn wanted_card(ctx: &Ctx, wanted: &Wanted) -> String {
    html! {
        div.card.card-wanted {
            div.card-kind { "Planned " (wanted_kind(wanted)) ", not written yet" }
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
    // The symbols of single notes are counted here and listed on the pages of their notes: as
    // one table they were the heaviest page of the site, and nobody reads ten thousand rows.
    let locals: Vec<usize> = (0..ctx.vault.notes.len()).filter(|&i| !notation.local[i].is_empty()).collect();
    let local_symbols: usize = locals.iter().map(|&i| notation.local[i].len()).sum();

    let description = "The symbols that mean the same on every page of the wiki, what each stands for and how many pages use it, and the spellings the wiki keeps to.";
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
                    (counted(local_symbols, "symbol is", "symbols are")) " declared by a single note, in "
                    (counted(locals.len(), "note", "notes")) ". "
                    "Each holds for the note that declares it and for the notes that build on it, "
                    "and is listed on the page of that note. "
                    "In any formula of the wiki, a symbol shows what it stands for when the pointer is on it. "
                    a href={ (ctx.prefix) "symbols.md" } { "All of them as one text file" }
                    ", to look through for the letter that other notes use for a quantity."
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
    layout(ctx, &Page::of("Symbol index", description, "symbols/"), main)
}

/// The statements in a cell of the page of what is open: each with its source, or a dash.
fn front_statements(ctx: &Ctx, statements: &[usize]) -> Markup {
    html! {
        @if statements.is_empty() { span.none { "—" } }
        @for (k, &statement) in statements.iter().enumerate() {
            @if k > 0 { "; " }
            (known_entry(ctx, statement))
        }
    }
}

/// The experiments in a cell of the page of what is open: the title of each, which leads to
/// the page of the statement that names it.
fn front_experiment(ctx: &Ctx, statement: usize, id: &str) -> Markup {
    let title = dlt_experiments::find(id).map_or(id.to_string(), |experiment| dlt_experiments::italics(experiment.title));
    html! { a href={ (ctx.href(statement)) "#experiment" } { (PreEscaped(title)) } }
}

/// The open conjectures as a table: where each is stated, what speaks for it and against it,
/// and whether it names an experiment.
fn front_conjectures(ctx: &Ctx, conjectures: &[front::Conjecture]) -> Markup {
    html! {
        table.known-table.front-table {
            thead {
                tr { th { "Conjecture" } th { "Stated for" } th { "Supported by" } th { "Contradicted by" } th { "Runs again" } }
            }
            tbody {
                @for entry in conjectures {
                    tr {
                        th scope="row" {
                            (known_entry(ctx, entry.note))
                            @if !entry.topics.is_empty() {
                                span.front-topics {
                                    "on "
                                    @for (k, &topic) in entry.topics.iter().enumerate() {
                                        @if k > 0 { ", " }
                                        (ctx.note_link(topic))
                                    }
                                }
                            }
                        }
                        td {
                            @if entry.settings.is_empty() { span.none { "no setting named" } }
                            @for (k, setting) in entry.settings.iter().enumerate() {
                                @if k > 0 { ", " }
                                (ctx.target_link(&setting.name))
                            }
                        }
                        td { (front_statements(ctx, &entry.supported_by)) }
                        td { (front_statements(ctx, &entry.contradicted_by)) }
                        td {
                            @match entry.experiment {
                                Some(id) => (front_experiment(ctx, entry.note, id)),
                                None => span.none { "—" },
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The headings that follow the problems on the page of what is open, for its contents.
fn open_headings(front: &front::Front) -> Vec<TocEntry> {
    let entry = |id: &str, text: &str| TocEntry {
        level: 2,
        id: id.to_string(),
        text: text.to_string(),
    };
    let mut out = vec![entry("conjectures", "Open conjectures")];
    if !front.own.is_empty() {
        out.push(entry("own", "Conjectures made in this wiki"));
    }
    if !front.settled.is_empty() {
        out.push(entry("settled", "Settled"));
    }
    out.push(entry("not-proved", "Observed and not proved"));
    out.push(entry("work", "Working on one"));
    out
}

/// The open problems that have an article, as a table: what states each precisely, what is
/// known so far and how, what runs again, and the wiki's own work on it. `listed` says that
/// the page lists the planned problems itself, as the hub of the open problems does.
fn open_written(ctx: &Ctx, front: &front::Front, listed: bool) -> Markup {
    let notes = &ctx.vault.notes;
    let written: Vec<(&front::Problem, usize)> = front
        .problems
        .iter()
        .filter_map(|problem| problem.note.map(|page| (problem, page)))
        .collect();
    let planned = front.problems.len() - written.len();
    html! {
        h2 #written { "Problems with articles" }
        p {
            @if written.is_empty() { "No open problem has an article yet" } @else { strong { (written.len()) } " of " }
            @if !written.is_empty() { (counted(front.problems.len(), "open problem has", "open problems have")) " an article" }
            ". A question can be worked on when it is stated precisely, when what is known about it stands in one place, "
            "and when what speaks for an answer can be run again: the table says how far the wiki has each problem in these three respects. "
            "It is made from the notes. The command " code { "dlt open" } " prints the same, "
            a href={ (ctx.prefix) "open.md" } { "open.md" } " has it as one file, "
            a href={ (ctx.prefix) "open.json" } { "open.json" } " has it as data, and "
            code { "dlt pack \"<name>\"" } " prints any one problem with everything it depends on."
            @if planned > 0 {
                " The other " (planned) " are planned: "
                @if listed { "the sections below list every problem by topic, and a red link is a page to write. " }
                @else { a href={ (ctx.prefix) "wanted/" } { "Wanted pages" } " lists them. " }
                (ctx.target_link("Contributing")) " says how."
            }
        }
        @if !written.is_empty() {
            table.known-table.front-table.front-problems {
                thead {
                    tr { th { "Problem" } th { "Stated precisely by" } th { "Known so far" } th { "Runs again" } th { "Work in this wiki" } }
                }
                tbody {
                    @for &(problem, page) in &written {
                        tr {
                            th scope="row" {
                                (ctx.note_link(page))
                                @if !problem.says.is_empty() { span.front-topics { (problem.says) } }
                                span.front-topics {
                                    a href={ (ctx.prefix) (crate::pack::path(&notes[page])) } { "Context" }
                                    @if let Some(path) = &problem.criteria {
                                        " · " a href={ (ctx.prefix) (path) } { "What would settle it" }
                                    }
                                    @if let Some(path) = &problem.approaches {
                                        " · " a href={ (ctx.prefix) (path) } { "Approaches tried" }
                                    }
                                }
                            }
                            td {
                                @if problem.conjectures.is_empty() { span.none { "no conjecture yet" } }
                                @else { (front_statements(ctx, &problem.conjectures)) }
                            }
                            td {
                                @let words = front::known_words(&problem.known);
                                @if words.is_empty() { span.none { "no literature statement indexed" } }
                                @else { a href={ (ctx.href(page)) "#known" } { (words) } }
                            }
                            td {
                                @if problem.experiments.is_empty() { span.none { "no experiment yet" } }
                                @for (k, &(id, statement)) in problem.experiments.iter().enumerate() {
                                    @if k > 0 { "; " }
                                    (front_experiment(ctx, statement, id))
                                }
                            }
                            td {
                                @if problem.research.is_empty() { span.none { "—" } }
                                @for (k, &statement) in problem.research.iter().enumerate() {
                                    @if k > 0 { "; " }
                                    span.kind-tag { (notes[statement].statement_label()) } " " (ctx.note_link(statement))
                                }
                                @if !problem.research.is_empty() { " " span.none { "(original, not peer reviewed)" } }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The open conjectures, those made in this wiki, what was settled, and how to work on one:
/// what follows the problems on the page of what is open.
fn open_statements(ctx: &Ctx, front: &front::Front) -> Markup {
    let gaps = known::gaps(ctx.topics()).len();
    html! {
        h2 #conjectures { "Open conjectures" }
        @if front.conjectures.is_empty() {
            p { "The wiki holds no open conjecture from the literature." }
        } @else {
            p {
                "The conjectures of the literature that the wiki holds and that nobody has proved or refuted, as far as their notes say. "
                "A result that is evidence for one says so in its " code { "supports" } " property, and one that cannot hold together with it in " code { "contradicts" }
                ". An empty cell says that the wiki records nothing there, and no more than that."
            }
            (front_conjectures(ctx, &front.conjectures))
        }
        @if !front.own.is_empty() {
            h2 #own { "Conjectures made in this wiki" }
            p.notice {
                "Original contributions to this wiki. They have not been peer reviewed; each page says what speaks for it and how far it has been checked."
            }
            (front_conjectures(ctx, &front.own))
        }
        @if !front.settled.is_empty() {
            h2 #settled { "Settled" }
            p { "The conjectures that the wiki holds and that are no longer open, with the results that settled them." }
            ul.known-gaps {
                @for entry in &front.settled {
                    li {
                        (known_entry(ctx, entry.note)) ": "
                        @if entry.proved { "proved" } @else { "refuted" }
                        @if entry.by.is_empty() { ", and the wiki does not hold the result that did it" } @else { " by " (front_statements(ctx, &entry.by)) }
                        "."
                    }
                }
            }
        }
        h2 #not-proved { "Observed and not proved" }
        p {
            "A third kind of open question has no page of its own. It is a setting in which the wiki holds an observation or a conjecture on a topic, and neither a proof nor a derivation. "
            @if gaps == 0 {
                "The wiki holds none at present."
            } @else {
                "The wiki holds " a href={ (ctx.prefix) "known/#gaps" } { (counted(gaps, "such setting", "such settings")) }
                ", listed on the page \"What is known\"."
            }
        }
        h2 #work { "Working on one" }
        p {
            "Research is welcome in this wiki and is kept apart from what the literature says. A conjecture, a proof, a derivation or an experiment of your own is a statement note with "
            code { "provenance: original" } ", your name or your model and its version, the date, and in " code { "about" }
            " the problem or the topic it is on. An empirical finding names an experiment that is run again on every change, and what cannot be run again is a conjecture with its evidence. "
            "Such a note appears here, on the page of its problem and under " a href={ (ctx.prefix) "research/" } { "Original research" }
            ", marked as not peer reviewed. " (ctx.target_link("Contributing")) " has the rules."
        }
    }
}

/// The body of the hub that lists the open problems: the page of what is open. The hub's own
/// words lead, then the problems that have an article with what the wiki has on each, then
/// the hub's lists of every problem by topic, then the conjectures.
fn open_hub_body(ctx: &Ctx, body: &str, toc: &[TocEntry]) -> String {
    let front = front::front(ctx.vault, ctx.an);
    let at = body.find("<h2").unwrap_or(body.len());
    let mut headings = vec![TocEntry {
        level: 2,
        id: "written".to_string(),
        text: "Problems with articles".to_string(),
    }];
    headings.extend(toc.iter().cloned());
    headings.extend(open_headings(&front));
    let whole = format!(
        "{}{}{}{}",
        &body[..at],
        open_written(ctx, &front, true).into_string(),
        &body[at..],
        open_statements(ctx, &front).into_string()
    );
    with_contents(&whole, &headings)
}

/// The page of what is open, for a wiki in which no hub lists the open problems: the open
/// problems and the open conjectures, each with what states it precisely, what is known so
/// far, what speaks for and against it and what runs again. Where a hub lists the problems,
/// that hub shows all of this and [`open_moved`] leads to it.
pub fn open(ctx: &Ctx) -> String {
    let front = front::front(ctx.vault, ctx.an);
    let page = dlt_core::config::site_page(dlt_core::config::OPEN_PAGE).expect("a page of the site");
    let main = html! {
        article {
            header.page-head {
                h1.page-title { (page.title) }
                p.page-summary { (page.about) }
            }
            div.body {
                (open_written(ctx, &front, false))
                (open_statements(ctx, &front))
            }
        }
    };
    layout(ctx, &Page::of(page.title, page.about, page.path), main)
}

/// What stands at the address of the page of what is open when a hub shows it: the way there.
pub fn open_moved(ctx: &Ctx, hub: usize) -> String {
    let note = &ctx.vault.notes[hub];
    moved_to(ctx.cfg, &note.title, &ctx.href(hub), &format!("wiki/{}/", note.slug))
}

/// How many statements the page "Original research" shows under "Latest". Every statement is on
/// the page of its line of work.
const LATEST_RESEARCH: usize = 25;

/// One original statement as a line of a list: what it is, its summary, and who wrote it when.
fn research_entry(ctx: &Ctx, i: usize, topics: bool) -> Markup {
    let note = &ctx.vault.notes[i];
    html! {
        li {
            span.kind-tag { (note.statement_label()) } " "
            (ctx.note_link(i))
            span.gloss { " — " (note.summary) }
            span.where {
                @if let Some(author) = &note.author { (author) }
                @if let Some(date) = &note.date { ", " (date) }
                @if let Some(review) = &note.review { ". " (review_label(note, review)) }
                @if note.experiment.is_some() { ". Runs again on every change" }
                @if topics && !note.linked("about").is_empty() {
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

/// The page of a line of work, from the root of the site.
fn research_line_path(ctx: &Ctx, line: &crate::research::Line) -> String {
    format!("research/{}/", ctx.vault.notes[line.topic].slug)
}

/// Original research: the lines of work, each with what it holds, the newest statements, and
/// the experiments that run again.
pub fn research(ctx: &Ctx) -> String {
    let vault = ctx.vault;
    let lines = crate::research::lines(vault, ctx.history);
    let mut latest: Vec<usize> = (0..vault.notes.len()).filter(|&i| vault.notes[i].is_original()).collect();
    latest.sort_by_key(|&i| std::cmp::Reverse(crate::research::written(vault, ctx.history, i)));
    let total = latest.len();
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
                @if lines.is_empty() {
                    p { "There are no original contributions yet." }
                } @else {
                    h2 #lines { "Lines of work" }
                    p {
                        (counted(total, "statement", "statements")) " in " (counted(lines.len(), "line", "lines"))
                        " of work. A line is the open problem that its statements are about, or else the article. "
                        "Its page has all of them in the order in which they were written. The same as one Markdown file, "
                        "for a language model that continues a line, is "
                        a href={ (ctx.prefix) "research.md" } { "research.md" } "."
                    }
                    table.known-table.front-table.research-table {
                        thead {
                            tr {
                                th { "Question or topic" }
                                th.num { "Results" }
                                th.num { "Conjectures" }
                                th.num { "Setups" }
                                th.num { "Run again" }
                                th { "Written" }
                            }
                        }
                        tbody {
                            @for line in &lines {
                                @let topic = &vault.notes[line.topic];
                                @let rigor = line.by_rigor(vault);
                                @let experiments = line.experiments(vault).len();
                                tr {
                                    th {
                                        span.kind-tag { (topic.kind.label()) }
                                        a href={ (ctx.prefix) (research_line_path(ctx, line)) } { (topic.title) }
                                    }
                                    td.num {
                                        @if line.results.is_empty() { "—" } @else {
                                            (line.results.len())
                                            span.where {
                                                @for (k, (how, count)) in rigor.iter().enumerate() {
                                                    @if k > 0 { ", " }
                                                    (count) " " (how)
                                                }
                                            }
                                        }
                                    }
                                    td.num { @if line.conjectures.is_empty() { "—" } @else { (line.conjectures.len()) } }
                                    td.num { @if line.setups.is_empty() { "—" } @else { (line.setups.len()) } }
                                    td.num { @if experiments == 0 { "—" } @else { (experiments) } }
                                    td {
                                        @if let Some((first, last)) = line.span(vault) {
                                            @if first == last { (first) } @else { (first) " to " (last) }
                                        }
                                        span.where { (line.authors(vault).join(", ")) }
                                    }
                                }
                            }
                        }
                    }
                    h2 #latest { "Latest" }
                    @if total > LATEST_RESEARCH {
                        p { "The " (LATEST_RESEARCH) " newest of " (total) " statements." }
                    }
                    ul.page-list { @for &i in latest.iter().take(LATEST_RESEARCH) { (research_entry(ctx, i, true)) } }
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
    layout(ctx, &Page::of("Original research", description, "research/"), main)
}

/// One line of work: the original statements on one question, the results and the conjectures
/// in the order in which they were written, then the setups they are stated in.
pub fn research_line(ctx: &Ctx, line: &crate::research::Line) -> String {
    let vault = ctx.vault;
    let topic = &vault.notes[line.topic];
    let title = format!("Research: {}", topic.title);
    let description = format!(
        "Original work in this wiki on the {} “{}”, in the order in which it was written.",
        topic.kind.label().to_lowercase(),
        topic.title
    );
    let experiments = line.experiments(vault);
    let main = html! {
        article {
            header.page-head {
                h1.page-title { (title) }
                p.page-summary { (description) }
            }
            div.body {
                p.notice {
                    "Nothing on this page has been peer reviewed. Each statement says how far it has been checked: "
                    "a draft has been checked by nobody but its author."
                }
                p {
                    span.kind-tag { (topic.kind.label()) } " " (ctx.note_link(line.topic))
                    span.gloss { " — " (topic.summary) }
                }
                p {
                    (counted(line.len(), "statement", "statements"))
                    @if let Some((first, last)) = line.span(vault) {
                        @if first == last { ", written on " (first) } @else { ", written from " (first) " to " (last) }
                    }
                    @let authors = line.authors(vault);
                    @if !authors.is_empty() { " by " (authors.join(", ")) }
                    ". The other lines of work are on "
                    a href={ (ctx.prefix) "research/" } { "Original research" } "."
                }
                @if !line.results.is_empty() {
                    h2 #results { "Results " span.count { "(" (line.results.len()) ")" } }
                    p { "The oldest first: a later result often rests on an earlier one." }
                    ol.page-list { @for &i in &line.results { (research_entry(ctx, i, false)) } }
                }
                @if !line.conjectures.is_empty() {
                    h2 #conjectures { "Conjectures " span.count { "(" (line.conjectures.len()) ")" } }
                    ul.page-list { @for &i in &line.conjectures { (research_entry(ctx, i, false)) } }
                }
                @if !line.setups.is_empty() {
                    h2 #setups { "Setups " span.count { "(" (line.setups.len()) ")" } }
                    p { "The definitions and assumptions that the results are stated with, by name." }
                    ul.page-list {
                        @for &i in &line.setups {
                            li {
                                span.kind-tag { (vault.notes[i].statement_label()) } " "
                                (ctx.note_link(i))
                                span.gloss { " — " (vault.notes[i].summary) }
                            }
                        }
                    }
                }
                @if !experiments.is_empty() {
                    h2 #experiments { "Experiments " span.count { "(" (experiments.len()) ")" } }
                    p { "Each is run again on every change to the wiki, and the change is rejected if a number is no longer what its statement says." }
                    ul.page-list {
                        @for id in &experiments {
                            @let named_by: Vec<usize> = line.statements().filter(|&i| vault.notes[i].experiment.as_deref() == Some(id)).collect();
                            li {
                                @match dlt_experiments::all().iter().find(|experiment| experiment.id == *id) {
                                    Some(experiment) => { (PreEscaped(dlt_experiments::italics(experiment.title))) }
                                    None => { code { (id) } }
                                }
                                span.where { "Behind " (ctx.note_list(&named_by)) "." }
                            }
                        }
                    }
                }
            }
        }
    };
    let path = research_line_path(ctx, line);
    layout(ctx, &Page::of(&title, &description, &path), main)
}

/// The page of results. The script fills it: it reads what is looked for from the address,
/// so that a search is a link like any other.
pub fn search(ctx: &Ctx) -> String {
    let pre = ctx.prefix;
    // What can be typed, each as a search that finds something in this wiki.
    let examples = [
        ("double descent", "a name, or a part of one"),
        ("ntk", "the first letters of a name"),
        (
            "bening overfiting",
            "typing errors are forgiven, and so are other endings and another order of the words",
        ),
        ("belkin 2019", "an author and a year, for a paper"),
        ("maximum margin", "words of the text of a page"),
    ];
    let main = html! {
        article.search-page {
            header.page-head { h1.page-title { "Search" } }
            form.search-form #search-form role="search" autocomplete="off" {
                input #search-page-input type="search" name="q" autofocus
                    placeholder="A name, its first letters, an author, or words of the text" aria-label="Search the wiki";
            }
            noscript {
                p {
                    "The search runs in your browser and needs its script. Without it, "
                    a href={ (pre) "all/" } { "All pages" } " lists every page by type and "
                    a href={ (pre) "wanted/" } { "Wanted pages" } " those that nobody has written."
                }
            }
            div #search-page-results aria-live="polite" {
                div.search-help {
                    p {
                        "The search looks through every page, statement, paper and figure of the wiki, and through the pages that are planned. "
                        "What names a page counts most, then its headings and its summary, then its text."
                    }
                    ul {
                        @for (query, what) in examples {
                            li { a href={ "?q=" (query.replace(' ', "+")) } { (query) } ": " (what) "." }
                        }
                    }
                    p {
                        "In a checkout of the repository the same search is " code { "./dlt search <words>" }
                        ", and " a href={ (pre) "search.json" } { "search.json" } " is the list that it looks through, for programs."
                    }
                }
            }
        }
    };
    let description = "Find a page, a statement, a paper or a figure by a few words of its name or its text. Typing errors are forgiven.";
    layout(ctx, &Page::of("Search", description, "search/"), main)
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
    let page = Page {
        title: "Page not found",
        description: "There is no page at this address.",
        path: None,
        note: None,
        listed: false,
    };
    layout(ctx, &page, main)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Notes with the names and aliases given, loaded as the vault loads them.
    fn notes(files: &[(&str, &str)]) -> Vec<Note> {
        // The tests of one run share a process and run at once: each has a folder of its own.
        static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let made = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("dlt-page-names-{}-{made}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (path, text) in files {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        let vault = Vault::load(&root, "wiki").unwrap();
        let _ = std::fs::remove_dir_all(&root);
        let mut notes = vault.notes;
        notes.sort_by(|a, b| a.title.cmp(&b.title));
        notes
    }

    #[test]
    fn a_search_title_carries_the_abbreviation_or_what_it_stands_for() {
        let notes = notes(&[
            (
                "frameworks/Neural tangent kernel.md",
                "---\ntype: framework\nsummary: \"A kernel.\"\naliases: [NTK, Tangent kernel, Neural tangent kernels]\n---\n",
            ),
            (
                "definitions/RoPE.md",
                "---\ntype: definition\nsummary: \"An embedding.\"\naliases: [Rotary position embedding]\n---\n",
            ),
            (
                "definitions/TC0.md",
                "---\ntype: definition\nsummary: \"A class.\"\naliases: [TC0 class, TC^0]\n---\n",
            ),
            (
                "definitions/Qwen2.5-7B.md",
                "---\ntype: definition\nsummary: \"A model.\"\naliases: [Qwen2.5 7B]\n---\n",
            ),
            (
                "definitions/Kernel ridge regression (definition).md",
                "---\ntype: definition\nsummary: \"An estimator.\"\naliases: [KRR, Kernel ridge regression]\n---\n",
            ),
        ]);
        let by = |title: &str| notes.iter().find(|note| note.title == title).unwrap();
        let ntk = by("Neural tangent kernel");
        assert_eq!(search_title(ntk), "Neural tangent kernel (NTK)");
        assert_eq!(other_names(ntk), ["NTK", "Tangent kernel"]);
        assert_eq!(search_title(by("RoPE")), "RoPE (Rotary position embedding)");
        // An alias that only respells the title, or contains it, adds nothing.
        assert_eq!(search_title(by("TC0")), "TC0");
        assert_eq!(other_names(by("TC0")), ["TC0 class"]);
        assert_eq!(search_title(by("Qwen2.5-7B")), "Qwen2.5-7B");
        assert!(other_names(by("Qwen2.5-7B")).is_empty());
        // A title with a qualifier keeps it, and an alias that is the title without it is left out.
        let krr = by("Kernel ridge regression (definition)");
        assert_eq!(search_title(krr), "Kernel ridge regression (definition)");
        assert_eq!(other_names(krr), ["KRR"]);
    }

    #[test]
    fn a_hub_and_a_paper_are_named_in_full_for_a_search_engine() {
        let notes = notes(&[
            (
                "hubs/Open problems.md",
                "---\ntype: hub\nsummary: \"Questions.\"\naliases: [Unsolved questions, Open problems in deep learning theory]\n---\n",
            ),
            ("hubs/Phenomena.md", "---\ntype: hub\nsummary: \"Regularities.\"\n---\n"),
            (
                "papers/smith2020result.md",
                "---\ntype: paper\ntitle: A result\nauthors: [Ann Smith]\nyear: 2020\narxiv: \"2001.00001\"\nsummary: \"A result.\"\n---\n",
            ),
        ]);
        let by = |title: &str| notes.iter().find(|note| note.title == title).unwrap();
        assert_eq!(search_title(by("Open problems")), "Open problems in deep learning theory");
        assert_eq!(search_title(by("Phenomena")), "Phenomena");
        assert_eq!(search_title(by("A result")), "A result (Smith 2020)");
    }

    #[test]
    fn the_words_of_a_note_are_its_own() {
        // A formula is one word, and what the note quotes from its source is not counted.
        assert_eq!(
            own_words("The risk is $R(f) = 0$ here.\n\n```quote\nmany words of a paper\n```\n\nAnd more."),
            7
        );
        assert_eq!(own_words(""), 0);
    }
}
