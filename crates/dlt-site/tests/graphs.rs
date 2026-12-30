//! The drawings of the graph end to end: a small vault on disk, built into a site.

use std::fs;
use std::path::PathBuf;

use dlt_core::analyze::analyze;
use dlt_core::config::{Config, NavItem, NavSection};
use dlt_core::model::Severity;
use dlt_core::vault::Vault;

const RESULT: &str = "---\ntype: result\nsummary: A result.\nrigor: proved\nprovenance: published\nsource: \"[[smith2020result]]\"\nlocator: \"Theorem 1\"\nreview: draft\n---\n";

/// A site in a temporary folder, removed when the test ends. The vault has one article that
/// embeds a theorem, which rests on a definition, an assumption and a lemma and comes from a
/// paper; a definition that nothing links to; and a page about the wiki itself.
struct Site {
    dir: PathBuf,
}

impl Site {
    fn new(name: &str) -> Site {
        let dir = std::env::temp_dir().join(format!("dlt-site-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let site = Site { dir };
        site.write(
            "Home.md",
            "---\ntype: home\nsummary: Home.\n---\nSee [[Rules]].\n\n## Ways in\n\nWhere to start.\n\n- [[Topic]] — a hub, with an [[Article]].\n\n## More\n\nWords.\n",
        );
        site.write(
            "hubs/Topic.md",
            "---\ntype: hub\nsummary: A hub.\nsymbol: '\\tau'\n---\n- [[Article]] — an article.\n",
        );
        site.write("meta/Rules.md", "---\ntype: meta\nsummary: Rules.\n---\nSee [[Article]].\n");
        site.write(
            "papers/smith2020result.md",
            "---\ntype: paper\ntitle: \"A result\"\nauthors: [Ann Smith]\nyear: 2020\narxiv: \"2001.00001\"\nsummary: A paper.\nreview: draft\n---\nText.\n",
        );
        site.write(
            "concepts/Article.md",
            "---\ntype: concept\nsummary: An article.\nhome: \"[[Topic]]\"\nstatus: partial\nreview: draft\n---\nIntroduction.\n\n![[Main theorem]]\n\n```widget\nid: double-descent-least-squares\ncaption: The [[risk]] in the [[main theorem]].\n```\n",
        );
        site.write(
            "results/Main theorem.md",
            &format!("{RESULT}With [[Gaussian inputs]], the [[risk]] is small.\n\n## Proof\n\nBy the [[key lemma]].\n"),
        );
        site.write(
            "results/Key lemma.md",
            &(RESULT.replace(
                "rigor: proved\n",
                "rigor: proved\nkind: lemma\nexperiment: least-squares-risk-limit\n",
            ) + "The [[risk]] is bounded.\n"),
        );
        site.write(
            "definitions/Risk.md",
            "---\ntype: definition\nkind: quantity\naliases: [Expected loss, RISK, Population risk]\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected loss.\n",
        );
        site.write(
            "definitions/Margin.md",
            "---\ntype: definition\nkind: quantity\nsummary: A distance.\nreview: draft\n---\nThe **margin** is a distance.\n",
        );
        site.write(
            "assumptions/Gaussian inputs.md",
            "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nreview: draft\n---\nThe inputs are standard normal.\n",
        );
        site.build("out", None);
        site
    }

    /// Builds the site into a directory of its own, with or without the module of the figures.
    fn build(&self, out: &str, module: Option<&[u8]>) {
        self.build_as(&self.config(), out, module);
    }

    /// A site that knows neither its address nor its repository, and has no sidebar of its own.
    fn config(&self) -> Config {
        Config {
            title: "Test".to_string(),
            tagline: String::new(),
            home_title: None,
            base_url: String::new(),
            repo_url: String::new(),
            branch: "main".to_string(),
            vault: "wiki".to_string(),
            nav: Vec::new(),
            doi: None,
            root: self.dir.clone(),
            file: "site.yaml".to_string(),
        }
    }

    fn build_as(&self, cfg: &Config, out: &str, module: Option<&[u8]>) {
        let vault = Vault::load(&self.dir.join("wiki"), "wiki").unwrap();
        let an = analyze(cfg, &vault);
        // The vault of the test has a page that nothing links to, which is a warning.
        assert!(an.diagnostics.iter().all(|d| d.severity != Severity::Error), "{:?}", an.diagnostics);
        dlt_site::site::build(cfg, &vault, &an, &self.dir.join(out), module).unwrap();
    }

    /// Runs git in the folder of the site, as an author of the test and without the
    /// configuration of whoever runs it.
    fn git(&self, arguments: &[&str]) {
        self.git_at(arguments, None);
    }

    /// Runs git, as a committer at the given time if one is named: the history orders commits
    /// by the time they were committed, and two commits of one test fall into the same second.
    fn git_at(&self, arguments: &[&str], committed: Option<&str>) {
        let mut command = std::process::Command::new("git");
        if let Some(time) = committed {
            command.env("GIT_COMMITTER_DATE", time);
        }
        let done = command
            .current_dir(&self.dir)
            .args([
                "-c",
                "user.name=Ann Smith",
                "-c",
                "user.email=ann@example.org",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(arguments)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("git runs");
        assert!(
            done.status.success(),
            "git {arguments:?}: {}",
            String::from_utf8_lossy(&done.stderr)
        );
    }

    fn write(&self, rel: &str, content: &str) {
        let path = self.dir.join("wiki").join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn page(&self, rel: &str) -> String {
        let path = self.dir.join("out").join(rel);
        fs::read_to_string(&path).unwrap_or_else(|_| panic!("no file {}", path.display()))
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// The part of `text` from `open` up to the next `close`.
fn part<'a>(text: &'a str, open: &str, close: &str) -> &'a str {
    let start = text.find(open).unwrap_or_else(|| panic!("no {open}"));
    let end = text[start..].find(close).unwrap_or_else(|| panic!("no {close} after {open}"));
    &text[start..start + end]
}

#[test]
fn a_page_is_the_same_file_until_what_it_shows_changes() {
    let site = Site::new("stable");
    let pages = [
        "wiki/margin/index.html",
        "wiki/risk/index.html",
        "wiki/main-theorem/index.html",
        "wiki/article/index.html",
    ];
    let before: Vec<String> = pages.iter().map(|page| site.page(page)).collect();
    // A note that none of them names, with a symbol of its own. It changes the index of the
    // search and the graph, and it comes before every other symbol in the order of the notes.
    site.write(
        "definitions/Aardvark width.md",
        "---\ntype: definition\nkind: quantity\nsummary: A width.\nreview: draft\n---\nThe **aardvark width** $\\zeta$ is a width.\n\n> [!notation]\n> - $\\zeta$ — the aardvark width.\n",
    );
    site.build("out", None);
    assert!(site.page("wiki/aardvark-width/index.html").contains("data-sym=\""));
    for (page, before) in pages.iter().zip(&before) {
        assert!(site.page(page) == *before, "{page} changed with a note that it does not show");
    }
}

#[test]
fn the_graph_shows_every_linked_page_once() {
    let site = Site::new("graph");
    let page = site.page("graph/index.html");
    // The graph is drawn with WebGL by the page's script and the module, from two files beside
    // the page. They carry a number of their own, which changes when the graph does: the number
    // that every page carries is that of the stylesheet, the script and the module.
    assert!(page.contains("<canvas class=\"gx\" tabindex=\"0\" role=\"img\""));
    assert!(page.contains("aria-label=\"The graph of all pages: 8 pages and "));
    assert!(page.contains("<canvas class=\"gx-names\" aria-hidden=\"true\">"));
    let stamp = part(&page, "data-numbers=\"graph.bin?v=", "\" ")
        .trim_start_matches("data-numbers=\"graph.bin?v=")
        .to_string();
    assert!(page.contains(&format!("data-names=\"names.txt?v={stamp}\"")), "{page}");
    assert!(stamp.len() == 10 && !page.contains(&format!("data-stamp=\"{stamp}\"")), "{page}");
    let script = site.page("assets/site.js");
    assert!(script.contains("wasm.gx_load(") && script.contains("canvas.getContext(\"webgl2\""));
    let numbers = fs::read(site.dir.join("out/graph/graph.bin")).unwrap();
    let graph = dlt_graph::data::Graph::read(&numbers, &site.page("graph/names.txt")).unwrap();
    // Home, the hub, the article, the paper, two results, a definition and an assumption. The
    // definition that nothing links to and the page about the wiki are not in the picture.
    assert_eq!(graph.nodes(), 8);
    assert!(graph.slugs.contains(&"main-theorem".to_string()) && graph.slugs.contains(&String::new()));
    assert!(!graph.slugs.contains(&"margin".to_string()) && !graph.slugs.contains(&"rules".to_string()));
    // A paper is named as it is cited, and every page has the colour of its family.
    assert!(graph.labels.contains(&"Smith 2020".to_string()));
    let colours: Vec<&str> = graph.kind.iter().map(|&k| graph.tables.kinds[k as usize].colour.as_str()).collect();
    for family in ["article", "statement", "paper", "hub"] {
        assert!(colours.contains(&family), "{colours:?}");
    }
    // A pair of pages has one link, named by its relation.
    let mut pairs: Vec<(u32, u32)> = graph.ends.iter().map(|&(a, b)| (a.min(b), a.max(b))).collect();
    let count = pairs.len();
    pairs.sort_unstable();
    pairs.dedup();
    assert!(count >= 8 && pairs.len() == count, "{:?}", graph.ends);
    let theorem = graph.slugs.iter().position(|slug| slug == "main-theorem").unwrap() as u32;
    let paper = graph.slugs.iter().position(|slug| slug == "smith2020result").unwrap() as u32;
    let k = graph.ends.iter().position(|&(a, b)| (a, b) == (theorem, paper)).unwrap();
    assert_eq!(graph.tables.relations[graph.relation[k] as usize].key, "source");
    assert!(graph.at.iter().all(|&(x, y)| x.is_finite() && y.is_finite()));
    // What the reader can choose: a lens, how many steps stand out, the types of page and the
    // kinds of link that occur.
    assert!(page.contains("<select name=\"lens\"") && page.contains("data-key=\"rests-on\""));
    assert!(page.contains("<select name=\"depth\""));
    assert!(page.contains("name=\"kind\"") && page.contains("name=\"group\""));
    // Without the script there is the small picture of the graph, and it has every page; it is
    // there too where the graph cannot be explored, and leads to the list of all pages.
    assert!(part(&page, "<noscript>", "</noscript>").contains(&format!("<img src=\"sketch.svg?v={stamp}\"")));
    assert_eq!(site.page("graph/sketch.svg").matches("<circle").count(), 8);
    assert!(page.contains(&format!("<div class=\"gx-still\" hidden data-picture=\"sketch.svg?v={stamp}\">")));
    assert!(page.contains("href=\"../all/\""));
    // The graph has the whole window: a bar with the way back in place of the sidebar. What
    // works the graph is hidden until the script that works it has run.
    assert!(page.contains("<body class=\"view\"") && !page.contains("class=\"sidebar\""));
    assert!(page.contains("<a class=\"view-back\" href=\"../\" data-back>"));
    assert!(page.contains("<form class=\"gx-tools\" hidden>") && page.contains("<div class=\"gx-zoom\" hidden>"));
    assert!(page.contains("<aside class=\"gx-panel\" hidden"));
    assert!(page.contains("href=\"../graph.json\""));
    // Every other page lists the graph in its sidebar.
    assert!(site.page("all/index.html").contains("href=\"../graph/\""));
}

#[test]
fn a_figure_has_a_page_of_its_own() {
    let site = Site::new("figure");
    let id = "double-descent-least-squares";
    // The first figure of the article is its picture. It stands at the top of the box at the
    // margin: the figure small and without words, its title and the caption. It opens the
    // figure's page, and has neither the drawing nor the controls. The text has no card for it.
    let article = site.page("wiki/article/index.html");
    let lead = part(&article, "<figure class=\"infobox-image\"", "</figure>");
    assert_eq!(lead.matches(&format!("href=\"../../figures/{id}/\"")).count(), 2, "{lead}");
    assert!(lead.contains("<svg class=\"fig fig-thumb\" viewBox=\"0 0 288 176\""), "{lead}");
    assert!(lead.contains("<span class=\"infobox-caption\">The <a "), "{lead}");
    assert!(!article.contains("<figure class=\"widget\""));
    assert!(!article.contains("fig-controls") && !article.contains("data-hover"));
    // The preview of a page has its picture too: the article, and the statements that the
    // caption says the figure illustrates. A paper has none.
    let small = "<span class=\"card-image\"><svg class=\"fig fig-thumb\" viewBox=\"0 0 168 96\"";
    assert!(site.page("cards/n/article.html").contains(small));
    assert!(site.page("cards/n/risk.html").contains(small) && site.page("cards/n/main-theorem.html").contains(small));
    assert!(site.page("wiki/risk/index.html").contains("<figure class=\"infobox-image\""));
    assert!(!site.page("cards/n/smith2020result.html").contains("card-image"));
    // The page of the figure fills the window. It has the controls, the drawing at the size
    // of a wide window, the caption with its links, and the way back to the article.
    let page = site.page(&format!("figures/{id}/index.html"));
    assert!(page.contains("<body class=\"view\"") && page.contains(&format!("data-figure=\"{id}\"")));
    assert!(page.contains("<a class=\"view-back\" href=\"../../wiki/article/\" data-back>"));
    assert!(part(&page, "<a class=\"view-back\"", "</a>").ends_with("Article"));
    assert!(page.contains("<form class=\"fig-controls\" hidden>") && page.contains("<fieldset class=\"fig-control fig-steps\">"));
    assert!(page.contains("viewBox=\"0 0 1040 600\"") && page.contains("<table>"));
    // The caption stands under the drawing. The buttons that zoom and the sheet with the
    // rest wait for the script.
    assert!(part(&page, "<p class=\"fv-caption\">", "</p>").contains("href=\"../../wiki/risk/\""));
    assert!(page.contains("<div class=\"fv-zoom\" hidden>") && page.contains("<aside class=\"fv-sheet\" id=\"fv-sheet\""));
    assert!(page.contains("<button class=\"fv-more\" type=\"button\" hidden"));
    let shows = part(&page, "What it shows", "How it is computed");
    assert!(
        shows.contains("href=\"../../wiki/risk/\"") && shows.contains("href=\"../../wiki/main-theorem/\""),
        "{shows}"
    );
    assert!(shows.contains("From <a") && shows.contains("href=\"../../wiki/article/\""));
    assert!(page.contains("The curve is the limiting risk") && page.contains("crates/dlt-figures/src/least_squares.rs"));
    assert!(page.contains("<title>Risk of minimum-norm least squares on isotropic features · Test</title>"));
    // The figure is a file too, shown on its page with how to credit it.
    let file = std::fs::read(site.dir.join(format!("out/figures/{id}.png"))).unwrap();
    assert!(file.starts_with(b"\x89PNG") && file.len() < 150_000, "{}", file.len());
    let shown = part(&page, "<section class=\"fv-picture\">", "</section>");
    assert!(
        shown.contains(&format!("<img src=\"../../figures/{id}.png\" alt=\"Risk of")),
        "{shown}"
    );
    assert!(
        shown.contains("rel=\"license\"") && shown.contains("Credit it as &quot;Test, CC BY 4.0&quot;"),
        "{shown}"
    );
    // A figure that no page shows has a page all the same, which leads back to the list.
    let unused = site.page("figures/double-descent-random-features/index.html");
    assert!(unused.contains("<a class=\"view-back\" href=\"../\" data-back>") && !unused.contains("What it shows"));
    // The list has every figure, with where it is shown, and the search finds a figure.
    let list = site.page("figures/index.html");
    assert_eq!(list.matches("<figure class=\"widget\"").count(), dlt_figures::all().len());
    assert!(list.contains(&format!("href=\"{id}/\"")) && list.contains("Shown on <a"));
    assert_eq!(list.matches("Shown on ").count(), 1);
    assert!(site.page("search.json").contains(&format!("\"address\":\"figures/{id}/\"")));
    assert!(site.page("wiki/risk/index.html").contains("href=\"../../figures/\""));
}

#[test]
fn the_front_page_shows_the_ways_in_and_the_tools() {
    let site = Site::new("home");
    let page = site.page("index.html");
    // What stands before the first section is the introduction, beside a sketch of the graph.
    let hero = part(&page, "<header class=\"home-hero\">", "</header>");
    assert!(hero.contains("<h1 class=\"home-title\">Test</h1>") && hero.contains("<p class=\"home-lede\">Home.</p>"));
    // In the tab of a browser the front page has the site's title, or the fuller name that the
    // configuration gives it; every other page has its own title before the site's.
    assert!(page.contains("<title>Test</title>"), "{}", part(&page, "<title>", "</title>"));
    let named = Config {
        home_title: Some("Test Wiki: a reference".to_string()),
        ..site.config()
    };
    site.build_as(&named, "named", None);
    let page = fs::read_to_string(site.dir.join("named/index.html")).unwrap();
    assert!(
        page.contains("<title>Test Wiki: a reference</title>")
            && page.contains("<meta property=\"og:title\" content=\"Test Wiki: a reference\">")
    );
    assert!(page.contains("<h1 class=\"home-title\">Test</h1>"));
    let article = fs::read_to_string(site.dir.join("named/wiki/article/index.html")).unwrap();
    // The name of the site beside its title is the one that the front page has before its colon.
    assert!(
        article.contains("<title>Article · Test Wiki</title>")
            && article.contains("<meta property=\"og:site_name\" content=\"Test Wiki\">"),
        "{}",
        part(&article, "<title>", "</title>")
    );
    // A paper is named as it is cited, and a title that leaves no room for the name of the site
    // stands alone.
    let paper = fs::read_to_string(site.dir.join("named/wiki/smith2020result/index.html")).unwrap();
    assert!(
        part(&paper, "<title>", "</title>").ends_with(" (Smith 2020) · Test Wiki"),
        "{}",
        part(&paper, "<title>", "</title>")
    );
    assert!(hero.contains("See <a ") && hero.contains("<svg class=\"gs\"") && hero.contains("href=\"graph/\""));
    // It counts nothing: how much the wiki holds is on the pages that list it.
    assert!(!hero.contains("<strong>") && !page.contains("home-numbers"));
    // A list of links with descriptions is a grid of boxes. A box says how much its hub holds.
    let ways = part(&page, "<ul class=\"ways\">", "</ul>");
    assert_eq!(ways.matches("<li>").count(), 1);
    assert!(ways.contains("<span class=\"way-name\"><a href=\"wiki/topic/\""), "{ways}");
    assert!(
        ways.contains("<span class=\"way-words\">a hub, with an <a href=\"wiki/article/\""),
        "{ways}"
    );
    assert!(ways.contains("<span class=\"way-count\">1 page</span>"), "{ways}");
    // The box of a hub shows the hub's symbol, set as a formula and hidden from a screen reader.
    assert!(
        ways.contains("<li><span class=\"hub-symbol way-symbol\" aria-hidden=\"true\"><span class=\"katex\">"),
        "{ways}"
    );
    // The section keeps its heading and what it says before the list, and the list is not
    // shown a second time.
    assert!(page.contains("<h2 id=\"ways-in\">Ways in</h2>") && page.contains("<p>Where to start.</p>"));
    assert_eq!(page.matches("a hub, with an").count(), 1);
    // The tools stand after the ways in and before the rest of the text.
    let (ways_at, tools_at, more_at) = (
        page.find("class=\"ways\"").unwrap(),
        page.find("id=\"tools\"").unwrap(),
        page.find("id=\"more\"").unwrap(),
    );
    assert!(ways_at < tools_at && tools_at < more_at);
    let tools = part(&page, "<ul class=\"tools\">", "</ul>");
    for href in [
        "graph/",
        "figures/",
        "bibliography/",
        "symbols/",
        "research/",
        "wanted/",
        "all/",
        "recent/",
    ] {
        assert!(
            tools.contains(&format!("<a class=\"tool-name\" href=\"{href}\">")),
            "{href}: {tools}"
        );
    }
    assert!(page.contains("<p>Words.</p>"));
}

#[test]
fn a_page_shows_its_neighbourhood() {
    let site = Site::new("neighbourhood");
    let page = site.page("wiki/main-theorem/index.html");
    let svg = part(&page, "<svg class=\"nb\"", "</svg>");
    // On the right what the theorem leads to, each page once and under its relation.
    for heading in ["Source", "Assumes", "Uses", "Proof uses"] {
        assert!(svg.contains(&format!(">{heading}</text>")), "{heading}: {svg}");
    }
    assert_eq!(svg.matches("href=\"../../wiki/risk/\"").count(), 1);
    // On the left what leads to it: the article that shows it.
    assert!(svg.contains("href=\"../../wiki/article/\""));
    assert!(page.contains("href=\"../../graph/?at=main-theorem\""));
    // A page without neighbours has no drawing, and neither has a page about the wiki.
    assert!(!site.page("wiki/margin/index.html").contains("<svg class=\"nb\""));
    assert!(!site.page("wiki/rules/index.html").contains("<svg class=\"nb\""));
}

#[test]
fn a_statement_shows_the_experiment_it_names() {
    let site = Site::new("experiment");
    let page = site.page("wiki/key-lemma/index.html");
    let section = part(&page, "<section class=\"listing experiment\">", "</section>");
    // What was measured, what was found when the site was built, and what was expected.
    assert!(section.contains("<td>mean risk at <i>p</i>/<i>n</i> = 0.5</td>"), "{section}");
    assert_eq!(section.matches("<td>yes</td>").count(), 4);
    assert!(section.contains("1.00, within 0.0500"));
    // A published statement is checked by the experiment and does not rest on it.
    assert!(section.contains("It is not taken from the source."));
    assert!(section.contains("cargo run -- reproduce least-squares-risk-limit"));
    assert!(section.contains("crates/dlt-experiments/src/least_squares_limit.rs"));
    // The research page lists the experiment with the statement behind which it stands.
    let research = site.page("research/index.html");
    let listed = part(&research, "id=\"experiments\"", "</ul>");
    assert!(listed.contains("Risk of minimum-norm least squares") && listed.contains("href=\"../wiki/key-lemma/\""));
    // A statement that names none has no such section.
    assert!(!site.page("wiki/main-theorem/index.html").contains("class=\"listing experiment\""));
}

#[test]
fn another_name_of_a_note_has_an_address_that_leads_to_it() {
    let site = Site::new("moved");
    // A note that was renamed keeps its old name as an alias, and with it the old address.
    for old in ["expected-loss", "population-risk"] {
        let page = site.page(&format!("wiki/{old}/index.html"));
        assert!(page.contains("<link rel=\"canonical\" href=\"../risk/\">"), "{page}");
        assert!(page.contains("<meta http-equiv=\"refresh\" content=\"0; url=../risk/\">"), "{page}");
        assert!(
            page.contains("location.replace(\"../risk/\" + location.search + location.hash);"),
            "{page}"
        );
        assert!(page.contains("<a href=\"../risk/\">Risk</a>"), "{page}");
    }
    // A name that differs from the note's own only in its case has the note's own address.
    assert!(site.page("wiki/risk/index.html").contains("<h1 class=\"page-title\">Risk</h1>"));
}

#[test]
fn a_page_names_the_stylesheet_and_the_script_of_its_own_build() {
    let site = Site::new("stamp");
    // A browser keeps the stylesheet and the script for a while. Their addresses carry a number
    // that changes with them, so that a new page is never shown with the old ones.
    let page = site.page("index.html");
    let stamp = part(&page, "assets/style.css?v=", "\"")
        .trim_start_matches("assets/style.css?v=")
        .to_string();
    assert!(stamp.len() == 10 && stamp.chars().all(|c| c.is_ascii_hexdigit()), "{stamp}");
    for rel in [
        "index.html",
        "wiki/article/index.html",
        "figures/double-descent-least-squares/index.html",
        "graph/index.html",
    ] {
        let page = site.page(rel);
        assert!(page.contains(&format!("assets/style.css?v={stamp}\"")), "{rel}");
        assert!(page.contains(&format!("assets/site.js?v={stamp}\"")), "{rel}");
        // The script asks for the module of the same build.
        assert!(page.contains(&format!("data-stamp=\"{stamp}\"")), "{rel}");
    }
    assert!(
        site.page("assets/site.js")
            .contains("\"assets/dlt.wasm?v=\" + (document.body.dataset.stamp || \"\")")
    );
    // With another module the stamp is another one.
    site.build("other", Some(b"module"));
    let page = site.page("../other/index.html");
    assert!(page.contains("assets/style.css?v=") && !page.contains(&format!("assets/style.css?v={stamp}\"")));
}

#[test]
fn the_site_says_what_changed_last() {
    let site = Site::new("history");
    // Two commits: the first writes the wiki, the second edits the article and adds a page.
    site.git(&["init", "-q", "-b", "main"]);
    site.git(&["add", "wiki"]);
    site.git(&["commit", "-q", "-m", "Write the wiki", "--date", "2026-03-01T10:00:00Z"]);
    let article = fs::read_to_string(site.dir.join("wiki/concepts/Article.md")).unwrap();
    site.write("concepts/Article.md", &(article + "\nMore.\n"));
    site.write(
        "definitions/Width.md",
        "---\ntype: definition\nkind: quantity\nsummary: A size.\nreview: draft\n---\nThe **width** is a size. See [[Article]].\n",
    );
    site.write(
        "concepts/Article.md",
        &(fs::read_to_string(site.dir.join("wiki/concepts/Article.md")).unwrap() + "\nSee [[width]].\n"),
    );
    site.git(&["add", "wiki"]);
    site.git(&["commit", "-q", "-m", "Say <more> & add the width", "--date", "2026-03-02T11:30:00Z"]);
    let cfg = Config {
        base_url: "https://example.org/dlt/".to_string(),
        repo_url: "https://example.org/repo".to_string(),
        ..site.config()
    };
    site.build_as(&cfg, "out", None);

    // The page of recent changes: the newest commit first, each with its pages by what happened
    // to them, and a link to the commit.
    let recent = site.page("recent/index.html");
    let (second, first) = (
        recent.find("Say &lt;more&gt; &amp; add the width").unwrap(),
        recent.find("Write the wiki").unwrap(),
    );
    assert!(second < first);
    assert!(recent.contains("<span class=\"change-by\">Ann Smith</span>"));
    assert!(recent.contains("href=\"https://example.org/repo/commit/"));
    let newest = &recent[second..first];
    let edited = part(newest, "change-kind change-edited", "</div>");
    assert!(
        edited.contains("href=\"../wiki/article/\"") && !edited.contains("wiki/width/"),
        "{edited}"
    );
    let added = part(newest, "change-kind change-new", "</div>");
    assert!(
        added.contains("href=\"../wiki/width/\"") && !added.contains("wiki/article/"),
        "{added}"
    );
    // The first commit added every page; its hub is named with its symbol and its paper as it is cited.
    let oldest = &recent[first..];
    assert!(oldest.contains("change-kind change-new") && !oldest.contains("change-kind change-edited"));
    assert!(oldest.contains("<span class=\"hub-symbol link-symbol\"") && oldest.contains(">Smith 2020<"));
    assert!(oldest.contains("href=\"../\">Front page</a>"));
    // A list of pages is no paragraph, since a long one folds its end away and a paragraph
    // cannot hold a fold.
    assert!(recent.contains("<div class=\"change-pages\">") && !recent.contains("<p class=\"change-pages\">"));

    // A page says when it was last changed, and a page of the first commit says that.
    let article = site.page("wiki/article/index.html");
    let changed = part(&article, "<p class=\"page-changed\">", "</p>");
    assert!(changed.contains("add the width") && changed.contains("Ann Smith") && changed.contains("href=\"../../recent/\""));
    assert!(part(&site.page("wiki/risk/index.html"), "<p class=\"page-changed\">", "</p>").contains("Write the wiki"));

    // The sitemap gives each page the day of its last change, and the feed has an entry for each commit.
    let sitemap = site.page("sitemap.xml");
    assert!(
        sitemap.contains("<url><loc>https://example.org/dlt/wiki/article/</loc><lastmod>"),
        "{sitemap}"
    );
    assert!(sitemap.contains("<loc>https://example.org/dlt/</loc>") && sitemap.contains("<loc>https://example.org/dlt/known/</loc>"));
    // The pages for whoever works on the wiki are not for a search engine's list.
    for path in ["recent/", "wanted/", "checking/", "search/"] {
        assert!(
            !sitemap.contains(&format!("<loc>https://example.org/dlt/{path}</loc>")),
            "{sitemap}"
        );
        assert!(
            site.page(&format!("{path}index.html"))
                .contains("<meta name=\"robots\" content=\"noindex\">")
        );
    }
    assert!(sitemap.contains("<loc>https://example.org/dlt/figures/double-descent-least-squares/</loc>"));
    let feed = site.page("feed.xml");
    assert_eq!(feed.matches("<entry>").count(), 2);
    assert!(feed.contains("<title>Say &lt;more&gt; &amp; add the width</title>") && feed.contains("<name>Ann Smith</name>"));
    assert!(feed.contains("https://example.org/dlt/wiki/width/"));

    // Without a repository there is no history, and the site says so and is built all the same.
    let bare = Site::new("no-history");
    assert!(bare.page("recent/index.html").contains("could not read the history"));
    assert!(!bare.page("wiki/article/index.html").contains("page-changed"));
    assert_eq!(bare.page("feed.xml").matches("<entry>").count(), 0);
}

#[test]
fn the_site_says_what_has_been_checked_and_what_waits() {
    let site = Site::new("checking");
    // The history names who wrote the wiki: a model, under the account of whoever ran it.
    site.git(&["init", "-q", "-b", "main"]);
    site.git(&["add", "wiki"]);
    site.git(&[
        "commit",
        "-q",
        "-m",
        "Write the wiki\n\nCo-Authored-By: Model One 1.0 <one@example.org>",
        "--date",
        "2026-03-01T10:00:00Z",
    ]);
    // Somebody else compares the lemma with its source.
    let lemma = fs::read_to_string(site.dir.join("wiki/results/Key lemma.md")).unwrap();
    site.write(
        "results/Key lemma.md",
        &(lemma.replace("review: draft\n", "review: source-checked\nchecked-by: Model Two 2.0\n")
            + "\n```quote\nLemma 2. The risk of the estimator is bounded by a constant for every sample.\n```\n"),
    );
    site.git(&["add", "wiki"]);
    site.git(&["commit", "-q", "-m", "Check the lemma", "--date", "2026-03-02T10:00:00Z"]);
    site.build("out", None);

    let page = site.page("checking/index.html");
    let body = part(&page, "<div class=\"body\">", "</article>");
    assert!(body.contains("The wiki has 5 statements"), "{body}");
    assert!(
        body.contains("<strong>1</strong> of them has been compared with its source by somebody other than its writer."),
        "{body}"
    );
    assert!(body.contains("<strong>1</strong> keep the words"), "{body}");
    // What waits, the statement that the most pages show first, with its source and its writer.
    let waiting = part(body, "id=\"waiting\"", "id=\"checked\"");
    let first = part(waiting, "<tbody><tr>", "</tr>");
    assert!(
        first.contains(">Main theorem</a>") && first.contains(">Smith 2020</a>, Theorem 1"),
        "{first}"
    );
    assert!(first.contains("<td class=\"num\">1</td><td>Model One 1.0</td>"), "{first}");
    assert!(!waiting.contains(">Key lemma</a>"));
    // What has been checked, and by whom.
    let checked = &body[body.find("id=\"checked\"").unwrap()..];
    assert!(
        checked.contains(">Key lemma</a>") && checked.contains("<td>Source-checked by Model Two 2.0</td>"),
        "{checked}"
    );
    assert!(
        checked.contains("<td>Model One 1.0</td>"),
        "whoever checked the lemma did not write it: {checked}"
    );

    // The front page names the count, and the article says how many of its statements are checked.
    let front = site.page("index.html");
    assert!(front.contains("1 of 5 statements have been compared with their sources"), "{front}");
    let article = site.page("wiki/article/index.html");
    let notice = part(&article, "<p class=\"notice\">", "</p>");
    assert!(notice.starts_with("<p class=\"notice\">This page is a draft. Of the 1 statement it shows, none has been compared with its source by somebody other than its writer"), "{notice}");
    assert!(notice.contains("href=\"../../checking/\""), "{notice}");
}

#[test]
fn the_site_says_what_is_known_and_in_which_setting() {
    let site = Site::new("known");
    // Two hubs plan a model system and an architecture.
    site.write(
        "hubs/Models.md",
        "---\ntype: hub\nsummary: Model systems.\nlists: model\n---\n- [[Toy model]] — a model.\n",
    );
    site.write(
        "hubs/Networks.md",
        "---\ntype: hub\nsummary: Architectures.\nlists: architecture\n---\n- [[Deep nets]] — an architecture.\n",
    );
    // The assumption is a setting: it names the model system. The theorem holds under it, which
    // its statement says with a link.
    site.write(
        "assumptions/Gaussian inputs.md",
        "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nmodels: [\"[[Toy model]]\"]\nreview: draft\n---\nThe inputs are standard normal.\n",
    );
    // An observation and a conjecture in an architecture, and an observation that names no
    // setting. They are filed under the article, which does not show them.
    let filed = |setting: &str| format!("{setting}about: [\"[[Article]]\"]\nreview:");
    site.write(
        "results/An observation.md",
        &(RESULT
            .replace("rigor: proved", "rigor: empirical")
            .replace("review:", &filed("architectures: [\"[[Deep nets]]\"]\n"))
            + "Deep nets do it too.\n"),
    );
    site.write(
        "results/Another observation.md",
        &(RESULT.replace("rigor: proved", "rigor: empirical").replace("review:", &filed("")) + "It is seen elsewhere.\n"),
    );
    site.write(
        "conjectures/A guess.md",
        "---\ntype: conjecture\nsummary: A guess.\nstatus: open\nprovenance: published\nsource: \"[[smith2020result]]\"\nlocator: \"Conjecture 1\"\narchitectures: [\"[[Deep nets]]\"]\nabout: [\"[[Article]]\"]\nreview: draft\n---\nThe [[risk]] is small in deep nets.\n",
    );
    site.build("out", None);

    // The article: a row for each setting, a column for each way of knowing.
    let page = site.page("wiki/article/index.html");
    let table = part(&page, "id=\"known\"", "</section>");
    let heads = part(table, "<thead>", "</thead>");
    for heading in ["Setting", "Proved", "Heuristic", "Empirical", "Conjectured"] {
        assert!(heads.contains(&format!(">{heading}</th>")), "{heading}: {heads}");
    }
    let rows: Vec<&str> = part(table, "<tbody>", "</tbody>").split("<tr").skip(1).collect();
    assert_eq!(rows.len(), 3, "{table}");
    let cells = |row: &str| -> Vec<String> { row.split("<td>").skip(1).map(|cell| cell.to_string()).collect() };
    // The setting with the most statements first. A planned page is a link to what it will be.
    assert!(
        rows[0].contains(">Deep nets</a><span class=\"kind-tag\">Architecture</span>"),
        "{}",
        rows[0]
    );
    assert!(rows[0].contains("class=\"wikilink new\""), "{}", rows[0]);
    let deep = cells(rows[0]);
    assert!(
        !deep[0].contains("<a") && !deep[1].contains("<a"),
        "nothing is proved or derived there: {deep:?}"
    );
    assert!(
        deep[2].contains(">An observation</a>") && deep[2].contains(">Smith 2020</a>"),
        "{deep:?}"
    );
    assert!(deep[3].contains(">A guess</a>"), "{deep:?}");
    // The theorem names no setting itself: it holds under an assumption that does.
    assert!(
        rows[1].contains(">Toy model</a><span class=\"kind-tag\">Model system</span>"),
        "{}",
        rows[1]
    );
    assert!(cells(rows[1])[0].contains(">Main theorem</a>"), "{}", rows[1]);
    // What names no setting stands in the last row. The lemma is on no article.
    assert!(
        rows[2].contains("class=\"unplaced\"") && rows[2].contains("No setting named"),
        "{}",
        rows[2]
    );
    assert!(cells(rows[2])[2].contains(">Another observation</a>"), "{}", rows[2]);
    assert!(!table.contains(">Key lemma</a>"));

    // The page of every topic counts the same, and names where something is seen and not proved.
    let page = site.page("known/index.html");
    let body = part(&page, "<div class=\"body\">", "</article>");
    assert!(body.contains("The wiki holds 5 results and open conjectures"), "{body}");
    assert!(body.contains("<strong>3</strong> of them name"), "{body}");
    let row = part(part(body, "id=\"concept\"", "</table>"), "<tbody>", "</tbody>");
    assert!(row.contains(">Article</a>"), "{row}");
    let cells: Vec<&str> = row.split("<td").skip(1).collect();
    assert_eq!(cells.len(), 3, "{row}");
    assert!(cells[0].contains("href=\"../wiki/article/#known\""), "{cells:?}");
    assert!(
        cells[0].contains(">1 empirical</span>") && cells[0].contains(">1 conjectured</span>"),
        "{cells:?}"
    );
    assert!(cells[1].contains(">1 proved</span>"), "{cells:?}");
    assert!(
        cells[2].starts_with(" class=\"unplaced\"") && cells[2].contains(">1 empirical</span>"),
        "{cells:?}"
    );
    let gaps = &body[body.find("id=\"gaps\"").unwrap()..];
    assert!(
        gaps.contains(">Article</a> in ") && gaps.contains(">Deep nets</a>: ") && gaps.contains(">A guess</a>"),
        "{gaps}"
    );
    assert!(!gaps.contains(">Toy model</a>"), "{gaps}");

    // The hub of the article has the row of the article.
    let page = site.page("wiki/topic/index.html");
    let table = part(&page, "id=\"known\"", "</section>");
    assert!(table.contains(">Article</a>") && table.contains(">1 proved</span>"), "{table}");
    // A page with no result on its subject has no such table.
    assert!(!site.page("wiki/models/index.html").contains("id=\"known\""));
}

#[test]
fn a_page_says_how_to_cite_the_version_that_was_read() {
    let site = Site::new("cite");
    // Without a history and an address there is no version to name: the citation is the title.
    let page = site.page("wiki/article/index.html");
    let cite = part(&page, "<summary>Cite this page</summary>", "</details>");
    assert!(
        cite.contains("<p>Test contributors. &quot;Article.&quot; Test. wiki/article/</p>"),
        "{cite}"
    );
    assert!(cite.contains("@misc{dlt-article,") && !cite.contains("ersion"), "{cite}");

    // With both, it names the commit and keeps the address of the file at that commit.
    site.write(
        "results/Our bound.md",
        "---\ntype: result\nsummary: A new bound.\nrigor: proved\nprovenance: original\nauthor: A model 1.0\ndate: \"2026-12-08\"\nabout: [\"[[Article]]\"]\nreview: draft\n---\nThe [[risk]] is at most one.\n\n## Proof\n\nDirect.\n",
    );
    site.git(&["init", "-q", "-b", "main"]);
    site.git(&["add", "wiki"]);
    site.git(&["commit", "-q", "-m", "Write the wiki"]);
    let cfg = Config {
        base_url: "https://example.org/dlt/".to_string(),
        repo_url: "https://example.org/repo".to_string(),
        doi: Some("10.1234/dlt".to_string()),
        ..site.config()
    };
    site.build_as(&cfg, "out", None);
    let head = String::from_utf8(
        std::process::Command::new("git")
            .current_dir(&site.dir)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let (head, short) = (head.trim(), &head[..7]);
    let page = site.page("wiki/article/index.html");
    let cite = part(&page, "<summary>Cite this page</summary>", "</details>");
    assert!(
        cite.contains(&format!("Test contributors. &quot;Article.&quot; Test, version {short} of ")),
        "{cite}"
    );
    assert!(cite.contains("The wiki changes."), "{cite}");
    assert!(cite.contains("https://example.org/dlt/wiki/article/ doi:10.1234/dlt."), "{cite}");
    assert!(
        cite.contains(&format!(
            "This version: https://example.org/repo/blob/{head}/wiki/concepts/Article.md</p>"
        )),
        "{cite}"
    );
    assert!(cite.contains(&format!("  version      = {{{short}}},")), "{cite}");
    assert!(cite.contains("  doi          = {10.1234/dlt},"), "{cite}");
    assert!(cite.contains("cite the paper that it comes from as well"), "{cite}");
    // Work that was first published here has an author, and its file name has a space.
    let page = site.page("wiki/our-bound/index.html");
    let cite = part(&page, "<summary>Cite this page</summary>", "</details>");
    assert!(cite.contains("<p>A model 1.0. &quot;Our bound.&quot; Test, version"), "{cite}");
    assert!(cite.contains("/wiki/results/Our%20bound.md"), "{cite}");
    assert!(cite.contains("  author       = {{A model 1.0}},"), "{cite}");
    assert!(cite.contains("has not been peer reviewed"), "{cite}");
    // A paper is cited as the paper, and a hub is not cited.
    assert!(!site.page("wiki/smith2020result/index.html").contains("Cite this page"));
    assert!(!site.page("wiki/topic/index.html").contains("Cite this page"));
}

#[test]
fn original_research_is_shown_by_the_question_it_works_on() {
    let site = Site::new("research-lines");
    site.write(
        "hubs/Problems.md",
        "---\ntype: hub\nsummary: Open problems.\nlists: open-problem\n---\n- [[A hard question]] — whether it holds.\n",
    );
    site.write(
        "open-problems/A hard question.md",
        "---\ntype: open-problem\nsummary: Whether it holds.\nhome: \"[[Problems]]\"\nstatus: open\nreview: draft\n---\n> [!open]\n> Does it hold?\n\n## The question\n\nWhether the [[risk]] vanishes.\n\n## What is known\n\n![[Main theorem]]\n\n## What a solution would look like\n\nA proof.\n",
    );
    let original = |kind: &str, summary: &str, date: &str, about: &str, body: &str| {
        format!(
            "---\ntype: {kind}\nsummary: {summary}\nprovenance: original\nauthor: A model 1.0\ndate: \"{date}\"\nabout: [{about}]\nreview: draft\n---\n{body}\n"
        )
    };
    let proved = |summary: &str, date: &str, about: &str| {
        original(
            "result",
            summary,
            date,
            about,
            "The [[risk]] vanishes in one case.\n\n## Proof\n\nBy inspection.",
        )
        .replace("provenance:", "rigor: proved\nprovenance:")
    };
    // A statement is of the line of the open problem that it is about, wherever it names it.
    site.write(
        "results/Zeta step.md",
        &proved("The first step.", "2026-12-13", "\"[[Article]]\", \"[[A hard question]]\""),
    );
    site.write(
        "conjectures/Our guess.md",
        &original(
            "conjecture",
            "Our guess.",
            "2026-12-12",
            "\"[[A hard question]]\"",
            "The [[risk]] is zero.\n\n## Evidence\n\nIt is small in every run.",
        )
        .replace("provenance:", "status: open\nprovenance:"),
    );
    site.write(
        "assumptions/Our setup.md",
        &original(
            "assumption",
            "A setup of our own.",
            "2026-12-12",
            "\"[[A hard question]]\"",
            "The inputs are signs.",
        )
        .replace("provenance:", "axis: data\nprovenance:"),
    );
    // One that is about no open problem is of the line of its article.
    site.write("results/A side remark.md", &proved("A remark.", "2026-12-10", "\"[[Article]]\""));
    site.git(&["init", "-q", "-b", "main"]);
    site.git(&["add", "wiki"]);
    let first = "2026-12-13T10:00:00Z";
    site.git_at(&["commit", "-q", "-m", "Write the wiki", "--date", first], Some(first));
    // A second result of the same day, written later: its name would sort before the first.
    site.write(
        "results/Alpha step.md",
        &proved("The second step.", "2026-12-13", "\"[[A hard question]]\""),
    );
    site.git(&["add", "wiki"]);
    let second = "2026-12-13T12:00:00Z";
    site.git_at(&["commit", "-q", "-m", "A second step", "--date", second], Some(second));
    site.build("out", None);

    // The page of original research names the lines of work, the largest first, with what each holds.
    let research = site.page("research/index.html");
    let body = part(&research, "<div class=\"body\">", "</article>");
    assert!(body.contains("5 statements in 2 lines of work."), "{body}");
    let table = part(body, "<table class=\"known-table front-table research-table\">", "</table>");
    let rows: Vec<&str> = table.split("<tr>").skip(2).collect();
    assert_eq!(rows.len(), 2, "{table}");
    assert!(
        rows[0].contains("<span class=\"kind-tag\">Open problem</span><a href=\"../research/a-hard-question/\">A hard question</a>"),
        "{}",
        rows[0]
    );
    assert!(rows[0].contains("<td class=\"num\">2<span class=\"where\">2 proved</span></td><td class=\"num\">1</td><td class=\"num\">1</td><td class=\"num\">—</td>"), "{}", rows[0]);
    assert!(
        rows[0].contains("2026-12-12 to 2026-12-13<span class=\"where\">A model 1.0</span>"),
        "{}",
        rows[0]
    );
    assert!(
        rows[1].contains("<a href=\"../research/article/\">Article</a>") && rows[1].contains("2026-12-10"),
        "{}",
        rows[1]
    );
    // The newest statements are listed with what they are about.
    let latest = part(body, "id=\"latest\"", "</ul>");
    assert!(latest.find("Alpha step").unwrap() < latest.find("Zeta step").unwrap(), "{latest}");
    assert!(
        latest.contains("About <a class=\"wikilink\" href=\"../wiki/a-hard-question/\">A hard question</a>"),
        "{latest}"
    );

    // The page of a line has its results in the order in which they were written, within a day
    // by the commit that added them, then its conjectures and the setups.
    let line = site.page("research/a-hard-question/index.html");
    assert!(line.contains("<h1 class=\"page-title\">Research: A hard question</h1>"), "{line}");
    let body = part(&line, "<div class=\"body\">", "</article>");
    assert!(
        body.contains("href=\"../../wiki/a-hard-question/\"") && body.contains("Whether it holds."),
        "{body}"
    );
    assert!(
        body.contains("4 statements, written from 2026-12-12 to 2026-12-13 by A model 1.0."),
        "{body}"
    );
    assert!(body.contains("<a href=\"../../research/\">Original research</a>"), "{body}");
    let results = part(body, "id=\"results\"", "</ol>");
    assert!(
        results.find("Zeta step").unwrap() < results.find("Alpha step").unwrap(),
        "{results}"
    );
    assert!(!results.contains("A side remark"), "{results}");
    assert!(part(body, "id=\"conjectures\"", "</ul>").contains("Our guess"));
    assert!(part(body, "id=\"setups\"", "</ul>").contains("Our setup"));
    assert!(!body.contains("id=\"experiments\""), "{body}");
    // The article of the problem leads to the page of its line.
    let problem = site.page("wiki/a-hard-question/index.html");
    let section = part(&problem, "id=\"research\"", "</section>");
    assert!(
        section.contains("<a href=\"../../research/a-hard-question/\">its page</a>"),
        "{section}"
    );

    // The same as one Markdown file, for a language model that continues a line, and the pages
    // of the lines in the sitemap with the moment at which a statement of theirs last changed.
    let file = site.page("research.md");
    let hard = part(&file, "## A hard question", "## Article");
    assert!(
        hard.contains("Open problem: [A hard question](wiki/a-hard-question.md) — Whether it holds."),
        "{hard}"
    );
    assert!(
        hard.contains("1. [Zeta step](wiki/zeta-step.md) — The first step. (theorem, A model 1.0, 2026-12-13)\n2. [Alpha step]"),
        "{hard}"
    );
    assert!(
        hard.contains("Conjectures:\n\n- [Our guess]") && hard.contains("Setups:\n\n- [Our setup]"),
        "{hard}"
    );
    assert!(!file.contains("    "), "{file}");
    assert!(site.page("llms.txt").contains("- [research.md](research.md)"));
    let sitemap = site.page("sitemap.xml");
    assert!(
        sitemap.contains("<loc>research/a-hard-question/</loc><lastmod>2026-12-13T12:00:00Z</lastmod>"),
        "{sitemap}"
    );
}

#[test]
fn the_site_says_what_is_open_and_what_bears_on_it() {
    let site = Site::new("open");
    // A hub plans two open problems, and one of them is written.
    site.write(
        "hubs/Problems.md",
        "---\ntype: hub\nsummary: Open problems.\nlists: open-problem\n---\n- [[A hard question]] — whether it holds.\n- [[Another question]] — why it happens.\n",
    );
    site.write(
        "open-problems/A hard question.md",
        "---\ntype: open-problem\nsummary: Whether it holds.\nhome: \"[[Problems]]\"\nstatus: open\nreview: draft\n---\n> [!open]\n> Does it hold?\n\n## The question\n\n![[A guess]]\n\n## What is known\n\n![[Main theorem]]\n\n## What a solution would have to show\n\nThat it holds.\n\n## Approaches tried\n\nNone.\n",
    );
    // A conjecture of the literature states it, and an observation speaks for the conjecture.
    let conjecture = |status: &str| {
        format!(
            "---\ntype: conjecture\nsummary: A guess.\nstatus: {status}\nprovenance: published\nsource: \"[[smith2020result]]\"\nlocator: \"Conjecture 1\"\nreview: draft\n---\nThe [[risk]] vanishes.\n"
        )
    };
    site.write("conjectures/A guess.md", &conjecture("open"));
    site.write(
        "results/An observation.md",
        &(RESULT
            .replace("rigor: proved", "rigor: empirical")
            .replace("review:", "supports: [\"[[A guess]]\"]\nabout: [\"[[A hard question]]\"]\nreview:")
            + "It is seen.\n"),
    );
    // A proof of the wiki's own speaks for it as well.
    site.write(
        "results/Our special case.md",
        "---\ntype: result\nsummary: A special case.\nrigor: proved\nprovenance: original\nauthor: A model 1.0\ndate: \"2026-12-13\"\nsupports: [\"[[A guess]]\"]\nabout: [\"[[A hard question]]\"]\nreview: draft\n---\nThe [[risk]] vanishes in one case.\n\n## Proof\n\nBy inspection.\n",
    );
    // A conjecture of the wiki's own on the problem, and one of the literature that a lemma proved.
    site.write(
        "conjectures/Our guess.md",
        "---\ntype: conjecture\nsummary: Our guess.\nstatus: open\nprovenance: original\nauthor: A model 1.0\ndate: \"2026-12-09\"\nabout: [\"[[A hard question]]\"]\nreview: draft\n---\nThe [[risk]] is zero.\n\n## Evidence\n\nIt is small in every run.\n",
    );
    site.write("conjectures/An old guess.md", &conjecture("proved"));
    site.write(
        "results/Key lemma.md",
        &(RESULT.replace("review:", "implies: [\"[[An old guess]]\"]\nreview:") + "The [[risk]] is bounded.\n"),
    );
    site.build("out", None);

    // The hub that lists the problems is the page of what is open, and the address that the
    // page had leads to it.
    let page = site.page("wiki/problems/index.html");
    let moved = site.page("open/index.html");
    assert!(
        moved.contains("<link rel=\"canonical\" href=\"../wiki/problems/\">")
            && moved.contains("<meta http-equiv=\"refresh\" content=\"0; url=../wiki/problems/\">")
            && !moved.contains("noindex"),
        "{moved}"
    );
    // The written problem: what states it, what is known and how, and the wiki's own work.
    let problems = part(&page, "id=\"written\"", "id=\"conjectures\"");
    assert!(
        problems.contains("<strong>1</strong> of 2 open problems have an article"),
        "{problems}"
    );
    let written = part(problems, "wiki/a-hard-question/\"", "</tr>");
    assert!(written.contains("Whether it holds."), "{written}");
    let cells: Vec<&str> = written.split("<td").skip(1).collect();
    assert_eq!(cells.len(), 4, "{written}");
    assert!(
        cells[0].contains(">A guess</a>") && cells[0].contains(">Our guess</a>"),
        "stated by: {written}"
    );
    assert!(
        cells[1].contains("wiki/a-hard-question/#known\">1 proved, 1 empirical, 1 conjectured</a>"),
        "known so far: {written}"
    );
    assert!(cells[2].contains("no experiment yet"), "runs again: {written}");
    assert!(
        cells[3].contains(">Our guess</a>") && cells[3].contains("not peer reviewed"),
        "the wiki's work: {written}"
    );
    // The planned one is in the hub's own list, as a page to write, and not in the table.
    assert!(!problems.contains(">Another question</a>"), "{problems}");
    let planned = part(&page, ">Another question</a>", "</li>");
    assert!(planned.contains("why it happens."), "{planned}");
    // The table stands after the hub's own words, and the contents name every part.
    assert!(page.find("id=\"written\"").unwrap() < page.find("id=\"conjectures\"").unwrap());
    assert!(problems.contains("href=\"../../open.md\""), "{problems}");

    // The open conjecture of the literature, with what speaks for it. The wiki's own stands apart.
    let table = part(&page, "id=\"conjectures\"", "id=\"own\"");
    let row = part(table, ">A guess</a>", "</tr>");
    let cells: Vec<&str> = row.split("<td").skip(1).collect();
    assert_eq!(cells.len(), 4, "{row}");
    assert!(row.contains(">A hard question</a>"), "the topic: {row}");
    assert!(cells[0].contains("no setting named"), "{row}");
    assert!(cells[1].contains(">An observation</a>"), "supported by: {row}");
    assert!(cells[2].contains("—") && cells[3].contains("—"), "{row}");
    assert!(!table.contains(">Our guess</a>") && !table.contains(">An old guess</a>"), "{table}");
    let own = part(&page, "id=\"own\"", "id=\"settled\"");
    assert!(own.contains("not been peer reviewed") && own.contains(">Our guess</a>"), "{own}");
    // What was settled, and by what.
    let settled = part(&page, "id=\"settled\"", "id=\"not-proved\"");
    assert!(settled.contains(">An old guess</a>") && settled.contains("proved by"), "{settled}");
    assert!(settled.contains(">Key lemma</a>"), "{settled}");
    // The site lists the hub and not a second page: in the sidebar, in the search and in the
    // list of its addresses.
    let side = part(&page, "<nav class=\"sidebar\"", "</nav>");
    assert!(!side.contains("href=\"../../open/\""), "{side}");
    assert!(!site.page("index.html").contains("href=\"open/\""));
    assert!(!site.page("sitemap.xml").contains("open/</loc>"));
    assert!(!site.page("search.json").contains("\"address\":\"open/\""));
    // A sidebar that asks for the page gets the hub, once.
    let nav = |items: Vec<NavItem>| Config {
        nav: vec![NavSection {
            title: "Section".to_string(),
            items,
        }],
        ..site.config()
    };
    let open = || NavItem::Page { page: "open".to_string() };
    site.build_as(&nav(vec![open()]), "asked", None);
    let side = fs::read_to_string(site.dir.join("asked/wiki/article/index.html")).unwrap();
    let side = part(&side, "<nav class=\"sidebar\"", "</nav>");
    assert_eq!(side.matches("href=\"../../wiki/problems/\"").count(), 1, "{side}");
    site.build_as(&nav(vec![NavItem::Note("Problems".to_string()), open()]), "both", None);
    let side = fs::read_to_string(site.dir.join("both/wiki/article/index.html")).unwrap();
    let side = part(&side, "<nav class=\"sidebar\"", "</nav>");
    assert_eq!(side.matches("href=\"../../wiki/problems/\"").count(), 1, "{side}");

    // The same as one Markdown file, for a language model: llms.txt points at it.
    assert!(site.page("llms.txt").contains("open.md"));
    let text = site.page("open.md");
    assert!(text.starts_with("# What is open\n"), "{text}");
    let guess = part(&text, "### A guess\n", "\n### ");
    assert!(
        guess.contains("A guess.") && guess.contains("wiki/smith2020result.md), Conjecture 1"),
        "{guess}"
    );
    assert!(guess.contains("- Supported by: [An observation]("), "{guess}");
    // Each statement that bears on it says how it is known, and whether it is the wiki's own.
    assert!(guess.contains("wiki/an-observation.md) (empirical)"), "{guess}");
    assert!(
        guess.contains("wiki/our-special-case.md) (proved, first published in this wiki, not peer reviewed)"),
        "{guess}"
    );
    assert!(
        guess.contains("wiki/a-guess.md") && guess.contains("wiki/a-guess.pack.md"),
        "{guess}"
    );
    assert!(
        text.contains("## Conjectures made in this wiki (1), not peer reviewed\n\n### Our guess\n"),
        "{text}"
    );
    let problem = part(&text, "### A hard question\n", "\n### ");
    assert!(problem.contains("[Context](wiki/a-hard-question.pack.md)"));
    assert!(problem.contains("[Our special case](wiki/our-special-case.pack.md)"));
    assert!(problem.contains("[What would settle it](wiki/a-hard-question/#what-a-solution-would-have-to-show)"));
    assert!(written.contains("href=\"../../wiki/a-hard-question.pack.md\""));
    assert!(written.contains("href=\"../../wiki/a-hard-question/#approaches-tried\""));
    assert!(problem.contains("- Stated precisely by: [A guess]("), "{problem}");
    assert!(
        problem.contains("- Known so far: 1 proved, 1 empirical, 1 conjectured"),
        "{problem}"
    );
    assert!(text.contains("### Another question (planned, not written)"), "{text}");
    assert!(!text.contains("another-question.pack.md"));
    let pack = site.page("wiki/a-hard-question.pack.md");
    let literature = part(&pack, "## Literature\n", "## Original work in this wiki");
    assert!(literature.contains("[An observation](wiki/an-observation.pack.md)"));
    assert!(!literature.contains("Our special case"));
    assert!(pack.contains("[Our special case](wiki/our-special-case.pack.md) (Theorem, draft)"));
    assert!(site.page("wiki/our-special-case.pack.md").contains("## Proof\n\nBy inspection."));
    assert!(site.page("llms.txt").contains("open.json"));
    let index: serde_json::Value = serde_json::from_str(&site.page("open.json")).unwrap();
    assert_eq!(index["problems"][0]["known"]["proved"], 1);
    assert_eq!(index["problems"][0]["pack"], "wiki/a-hard-question.pack.md");
    assert_eq!(index["problems"][0]["approaches_tried"], "wiki/a-hard-question/#approaches-tried");
    assert_eq!(index["problems"][1]["written"], false);
    assert!(index["problems"][1]["pack"].is_null());
    assert!(index["problems"][1]["solution_criteria"].is_null());
    assert_eq!(index["conjectures"][0]["pack"], "wiki/a-guess.pack.md");
    assert_eq!(index["statements"]["Our special case"]["provenance"], "original");
    assert_eq!(index["statements"]["Our special case"]["review"], "draft");
    assert_eq!(index["statements"]["Our special case"]["pack"], "wiki/our-special-case.pack.md");
    let settled = &text[text.find("## Settled (1)").expect("a section of what is settled")..];
    assert!(
        settled.contains("[An old guess](") && settled.contains(": proved by [Key lemma]("),
        "{settled}"
    );
}

#[test]
fn a_problem_counts_results_named_in_what_is_known_once_and_links_to_their_conditions() {
    let site = Site::new("named-results");
    site.write(
        "hubs/Questions.md",
        "---\ntype: hub\nsummary: Questions.\nlists: open-problem\n---\n- [[A problem]] — A question.\n",
    );
    site.write(
        "open-problems/A problem.md",
        r#"---
type: open-problem
summary: A question.
home: "[[Questions]]"
status: open
review: draft
---
> [!open]
> How far does it extend?

## The question

See [[Main theorem]] for background.

## What is known

### One setting

See [[Key lemma|a partial result]] and [[Key lemma]].
The wiki also has [[Our example]].

## What a solution would have to show

Extend the result to another setting.

## Approaches tried

Compare [[Main theorem]].
"#,
    );
    // An original result may name another subject and only be mentioned here.
    site.write(
        "results/Our example.md",
        "---\ntype: result\nsummary: A special case.\nrigor: proved\nprovenance: original\nauthor: A model 1.0\ndate: \"2026-12-13\"\nabout: [\"[[Article]]\"]\nreview: draft\n---\nThe [[risk]] vanishes in one case.\n\n## Proof\n\nBy inspection.\n",
    );
    let mut cfg = site.config();
    cfg.base_url = "https://example.org/theory/".to_string();
    site.build_as(&cfg, "out", None);
    let index: serde_json::Value = serde_json::from_str(&site.page("open.json")).unwrap();
    let problem = &index["problems"][0];
    assert_eq!(problem["literature"], serde_json::json!(["Key lemma"]));
    assert_eq!(problem["original_work"], serde_json::json!(["Our example"]));
    assert_eq!(problem["known"]["proved"], 1);
    assert_eq!(problem["experiments"], serde_json::json!(["least-squares-risk-limit"]));
    assert_eq!(
        problem["solution_criteria"],
        "https://example.org/theory/wiki/a-problem/#what-a-solution-would-have-to-show"
    );
    assert_eq!(
        index["statements"]["Key lemma"]["pack"],
        "https://example.org/theory/wiki/key-lemma.pack.md"
    );
    let article = site.page("wiki/a-problem/index.html");
    assert!(article.contains("id=\"known\""));
    let hub = site.page("wiki/questions/index.html");
    assert!(hub.contains("wiki/a-problem/#known\">1 proved</a>"));
    assert!(hub.contains("wiki/key-lemma/#experiment"));
    let pack = site.page("wiki/a-problem.pack.md");
    assert!(pack.contains("[Key lemma](https://example.org/theory/wiki/key-lemma.pack.md)"));
    assert!(pack.contains("[Our example](https://example.org/theory/wiki/our-example.pack.md)"));
    assert!(pack.contains("`dlt reproduce least-squares-risk-limit`"));
    assert!(!pack.contains("main-theorem.pack.md"));
    assert!(site.page("open.md").contains("- Known so far: 1 proved"));
}

#[test]
fn a_page_comes_with_everything_it_depends_on_in_one_file() {
    let site = Site::new("pack");
    let pack = site.page("wiki/article.pack.md");
    // It says what it is, and where the page is.
    assert!(pack.starts_with("# Article\n\n> Concept. An article.\n"), "{pack}");
    assert!(pack.contains("How well the field understands the subject: partial."), "{pack}");
    // The statement that the page shows is written out where the page shows it, with where it
    // comes from and whether it has been checked.
    let text = part(&pack, "\n---\n\nIntroduction.", "\n---\n\n# What the page rests on");
    assert!(
        text.contains("Introduction.\n\n> **Theorem (Main theorem).** Smith 2020 [[smith2020result]], Theorem 1. Not checked by anybody but its writers.\n>\n> With [[Gaussian inputs]], the [[risk]] is small."),
        "{text}"
    );
    assert!(!text.contains("![[Main theorem]]"), "{text}");
    // A figure cannot be shown in a text: it is named, with its caption.
    assert!(
        text.contains("*Figure, interactive at figures/double-descent-least-squares/.* The [[risk]] in the [[main theorem]]."),
        "{text}"
    );
    // What the statement rests on follows: the assumption and the definition of its statement,
    // and the lemma of its proof. A definition that nothing uses is left out.
    let rests = part(&pack, "# What the page rests on", "# References");
    let order: Vec<usize> = [
        "**Assumption (Gaussian inputs).**",
        "**Definition (Risk).**",
        "**Lemma (Key lemma).**",
    ]
    .iter()
    .map(|heading| rests.find(heading).unwrap_or_else(|| panic!("{heading} is missing: {rests}")))
    .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{rests}");
    assert!(rests.contains("> The inputs are standard normal."), "{rests}");
    assert!(!pack.contains("Margin"), "{pack}");
    assert!(
        pack.ends_with("# References\n\n- [[smith2020result]]: Ann Smith (2020). A result. arXiv:2001.00001.\n"),
        "{pack}"
    );

    // The page leads to the file, for a reader and for a program.
    let page = site.page("wiki/article/index.html");
    assert!(page.contains("<a href=\"../../wiki/article.pack.md\""), "the tab");
    assert!(
        page.contains("title=\"This page with everything it depends on\" href=\"../../wiki/article.pack.md\""),
        "the link in the head"
    );
    // A statement has one too: its own text, and what it rests on.
    let pack = site.page("wiki/main-theorem.pack.md");
    assert!(
        pack.contains("**Theorem (Main theorem).** Smith 2020 [[smith2020result]], Theorem 1."),
        "{pack}"
    );
    assert!(pack.contains("Shown on: [[Article]].\n"), "{pack}");
    assert!(pack.contains("## Proof\n\nBy the [[key lemma]]."), "{pack}");
    assert!(pack.contains("> **Lemma (Key lemma).**"), "{pack}");
    // A hub and a paper have none.
    assert!(!site.dir.join("out/wiki/topic.pack.md").exists());
    assert!(!site.dir.join("out/wiki/smith2020result.pack.md").exists());
    assert!(!site.page("wiki/topic/index.html").contains(".pack.md"));
}

#[test]
fn the_site_is_searched_with_the_index_that_it_is_built_with() {
    let site = Site::new("search");
    // Every page has the search box. Without the script it leads to the page of results.
    let page = site.page("wiki/article/index.html");
    assert!(part(&page, "<form class=\"search\"", ">").contains("action=\"../../search/\""));
    assert!(part(&page, "<input id=\"search-input\"", ">").contains("name=\"q\""));
    let results = site.page("search/index.html");
    assert!(results.contains("id=\"search-page-input\"") && results.contains("<div id=\"search-page-results\""));
    assert!(results.contains("<noscript>") && results.contains("href=\"../all/\""));

    // The index that the reader's browser is handed is the one that the tool searches.
    let index = dlt_search::Index::from_text(&site.page("search-index.txt")).expect("the index is well formed");
    let first = |query: &str| {
        let found = index.search(query, &dlt_search::Options::default());
        found
            .hits
            .first()
            .map(|hit| index.docs[hit.doc].address.clone())
            .unwrap_or_default()
    };
    // A name with a typing error, another name, an author and a year, and words of the text.
    assert_eq!(first("main theorm"), "wiki/main-theorem/");
    assert_eq!(first("population risk"), "wiki/risk/");
    assert_eq!(first("smith 2020"), "wiki/smith2020result/");
    assert_eq!(first("introduction"), "wiki/article/");
    // A figure, a page of the site, and nothing for the front page, which the mark at the top
    // of every page leads to.
    assert_eq!(first("minimum norm least squares"), "figures/double-descent-least-squares/");
    assert_eq!(first("recent"), "recent/");
    assert!(index.docs.iter().all(|doc| !doc.address.is_empty()));
    // A formula is not text: its commands are not words that can be found.
    assert!(!index.terms.iter().any(|term| term == "tau"));

    // The same, as a list for a program that searches in its own way.
    let list: serde_json::Value = serde_json::from_str(&site.page("search.json")).unwrap();
    let risk = list
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["title"] == "Risk")
        .expect("the definition is listed");
    assert_eq!(risk["type"], "definition");
    assert_eq!(risk["file"], "wiki/definitions/Risk.md");
    assert_eq!(risk["address"], "wiki/risk/");
    assert_eq!(risk["aliases"][2], "Population risk");
    assert_eq!(list.as_array().unwrap().len(), index.docs.len());

    // A site that knows its address lets a browser search it from the address bar.
    assert!(!site.dir.join("out/opensearch.xml").exists() && !page.contains("rel=\"search\""));
    let cfg = Config {
        base_url: "https://example.org/dlt/".to_string(),
        ..site.config()
    };
    site.build_as(&cfg, "addressed", None);
    let addressed = |rel: &str| fs::read_to_string(site.dir.join("addressed").join(rel)).unwrap();
    assert!(addressed("opensearch.xml").contains("template=\"https://example.org/dlt/search/?q={searchTerms}\""));
    assert!(
        addressed("wiki/article/index.html")
            .contains("<link rel=\"search\" type=\"application/opensearchdescription+xml\" title=\"Test\" href=\"../../opensearch.xml\">")
    );
}

#[test]
fn a_page_tells_search_engines_and_programs_what_it_is() {
    let site = Site::new("discovery");
    let cfg = Config {
        tagline: "A test of a wiki.".to_string(),
        home_title: None,
        base_url: "https://example.org/dlt/".to_string(),
        repo_url: "https://example.org/repo".to_string(),
        nav: vec![NavSection {
            title: "Section".to_string(),
            items: vec![
                NavItem::Note("Topic".to_string()),
                NavItem::Page {
                    page: "recent".to_string(),
                },
            ],
        }],
        ..site.config()
    };
    site.build_as(&cfg, "out", None);

    // An article: its address, what a link to it shows, its Markdown, and what it is as data.
    let article = site.page("wiki/article/index.html");
    let head = part(&article, "<head>", "</head>");
    assert!(
        head.contains("<link rel=\"canonical\" href=\"https://example.org/dlt/wiki/article/\">"),
        "{head}"
    );
    assert!(head.contains("<meta property=\"og:title\" content=\"Article\">"));
    assert!(head.contains("<meta property=\"og:type\" content=\"article\">"));
    // A page with a figure is shown with the picture of the figure, and any other with the card.
    let picture = "https://example.org/dlt/figures/double-descent-least-squares.png";
    assert!(head.contains(&format!("<meta property=\"og:image\" content=\"{picture}\">")));
    assert!(head.contains("<meta property=\"og:image:width\" content=\"1200\"><meta property=\"og:image:height\" content=\"630\">"));
    assert!(head.contains("<meta property=\"og:image:alt\" content=\"Risk of minimum-norm least squares on isotropic features\">"));
    // The picture itself as data, with its licence, and beside the figure's page in the sitemap.
    let page = site.page("figures/double-descent-least-squares/index.html");
    assert!(page.contains("Credit it as &quot;Test (example.org/dlt), CC BY 4.0&quot;"));
    let shown = part(&page, "\"primaryImageOfPage\":", "</script>");
    assert!(shown.contains(&format!("\"contentUrl\":\"{picture}\"")), "{shown}");
    assert!(
        shown.contains("\"license\":\"https://creativecommons.org/licenses/by/4.0/\""),
        "{shown}"
    );
    assert!(site.page("sitemap.xml").contains(&format!(
        "figures/double-descent-least-squares/</loc><image:image><image:loc>{picture}</image:loc></image:image></url>"
    )));
    let paper = site.page("wiki/smith2020result/index.html");
    assert!(paper.contains("<meta property=\"og:image\" content=\"https://example.org/dlt/assets/card.png\">"));
    assert!(head.contains("type=\"text/markdown\"") && head.contains("href=\"../../wiki/article.md\""));
    assert!(head.contains("type=\"application/atom+xml\"") && head.contains("href=\"../../feed.xml\""));
    assert!(head.contains("href=\"../../assets/icon.svg\"") && head.contains("href=\"../../site.webmanifest\""));
    // An icon whose side is a multiple of 48 pixels, which search engines show beside a result.
    assert!(head.contains("sizes=\"192x192\" href=\"../../assets/icon-192.png\""));
    let data = part(head, "<script type=\"application/ld+json\">", "</script>");
    let data: serde_json::Value = serde_json::from_str(
        data.trim_start_matches("<script type=\"application/ld+json\">")
            .replace("<\\/", "</")
            .as_str(),
    )
    .unwrap();
    assert_eq!(data[0]["@type"], "Article");
    assert_eq!(data[0]["url"], "https://example.org/dlt/wiki/article/");
    assert_eq!(data[1]["@type"], "BreadcrumbList");
    assert_eq!(data[1]["itemListElement"][1]["item"], "https://example.org/dlt/wiki/topic/");
    // The last step of the way is the page itself, and needs no address.
    assert_eq!(data[1]["itemListElement"][2]["name"], "Article");
    assert!(data[1]["itemListElement"][2]["item"].is_null());
    // The article names the papers that it cites, by where they can be read.
    assert_eq!(data[0]["citation"][0], "https://arxiv.org/abs/2001.00001");
    // The front page is the site itself, and the Markdown it names exists.
    let home = site.page("index.html");
    assert!(home.contains("<link rel=\"canonical\" href=\"https://example.org/dlt/\">"));
    assert!(home.contains("\"@type\":\"WebSite\"") && home.contains("href=\"home.md\""));
    assert!(site.page("home.md").contains("Ways in") && site.page("wiki/article.md").contains("Introduction."));
    // A paper is described as the paper it is.
    let paper = site.page("wiki/smith2020result/index.html");
    assert!(paper.contains("\"@type\":\"ScholarlyArticle\"") && paper.contains("https://arxiv.org/abs/2001.00001"));
    // Every page says the way to it: a statement is under the article that shows it, below the
    // hub of the article, a paper in the bibliography, a page of the site under its list.
    let data_of = |page: &str| -> serde_json::Value {
        let data =
            part(page, "<script type=\"application/ld+json\">", "</script>").trim_start_matches("<script type=\"application/ld+json\">");
        serde_json::from_str(&data.replace("<\\/", "</")).unwrap()
    };
    let way = |page: &str| -> Vec<String> {
        let data = data_of(page);
        let steps = data
            .as_array()
            .unwrap()
            .iter()
            .find(|part| part["@type"] == "BreadcrumbList")
            .unwrap();
        let steps = steps["itemListElement"].as_array().unwrap();
        steps.iter().map(|step| step["name"].as_str().unwrap().to_string()).collect()
    };
    let theorem = site.page("wiki/main-theorem/index.html");
    assert_eq!(way(&theorem), ["Test", "Topic", "Article", "Main theorem"]);
    assert_eq!(
        part(&theorem, "<nav class=\"crumbs trail\"", "</nav>")
            .matches("<a href=\"../../wiki/")
            .count(),
        2
    );
    assert!(
        data_of(&theorem)[0]["citation"][0]
            .as_str()
            .unwrap()
            .contains("arxiv.org/abs/2001.00001")
    );
    assert_eq!(way(&paper)[..2], ["Test", "Bibliography"]);
    assert_eq!(way(&site.page("all/result/index.html")), ["Test", "All pages", "All results"]);
    assert_eq!(way(&site.page("known/index.html")), ["Test", "What is known"]);
    // A definition is a term with what it means, under the list of definitions if no article
    // shows it. One of a few words is not offered to a search engine yet.
    let margin = site.page("wiki/margin/index.html");
    assert_eq!(data_of(&margin)[0]["mainEntity"]["@type"], "DefinedTerm");
    assert_eq!(way(&margin)[1], "Definitions");
    assert!(margin.contains("<meta name=\"robots\" content=\"noindex\">") && !site.page("sitemap.xml").contains("wiki/margin/"));
    assert!(article.contains("<meta name=\"robots\" content=\"max-image-preview:large\">"));
    // The files for programs are described as a set of data on the page of the graph.
    let graph = data_of(&site.page("graph/index.html"));
    let data = graph.as_array().unwrap().iter().find(|part| part["@type"] == "Dataset").unwrap();
    for file in data["distribution"].as_array().unwrap() {
        let name = file["contentUrl"]
            .as_str()
            .unwrap()
            .strip_prefix("https://example.org/dlt/")
            .unwrap();
        assert!(site.dir.join("out").join(name).is_file(), "{name}");
    }
    // The address that a note had before sends a search engine on, in full, and stays in its list.
    let moved = site.page("wiki/population-risk/index.html");
    assert!(
        moved.contains("<link rel=\"canonical\" href=\"https://example.org/dlt/wiki/risk/\">") && !moved.contains("noindex"),
        "{moved}"
    );
    // The page for an address that does not exist is not for a search engine.
    let missing = site.page("404.html");
    assert!(missing.contains("<meta name=\"robots\" content=\"noindex\">") && !missing.contains("rel=\"canonical\""));
    assert!(!article.contains("noindex"));

    // The top bar leads to the repository, and the sidebar shows a hub with its symbol and a
    // page of the site by its title.
    let bar = part(&article, "<nav class=\"topnav\"", "</nav>");
    assert!(
        bar.contains("href=\"https://example.org/repo\"") && !bar.contains("recent/"),
        "{bar}"
    );
    let side = part(&article, "<nav class=\"sidebar\"", "</nav>");
    assert!(
        side.contains("<h2>Section</h2>") && side.contains("<span class=\"hub-symbol nav-symbol\""),
        "{side}"
    );
    assert!(side.contains("href=\"../../recent/\"") && side.contains(">Recent changes</a>"));
    // A sidebar that names the pages of the site does not list them a second time.
    assert!(!side.contains("<h2>The wiki</h2>"));
    assert!(part(&site.page("404.html"), "<nav class=\"sidebar\"", "</nav>").contains("Section"));
    // The hub is named with its symbol on its own page and where a page says that it belongs to it.
    assert!(
        site.page("wiki/topic/index.html")
            .contains("<span class=\"hub-symbol title-symbol\"")
    );
    assert!(part(&article, "<nav class=\"crumbs\"", "</nav>").contains("<span class=\"hub-symbol link-symbol\""));
    // The preview of the hub shows the symbol too, under a name that the preview of a declared
    // symbol does not use.
    assert!(site.page("cards/n/topic.html").contains("<span class=\"hub-symbol card-emblem\""));
    assert!(!site.page("cards/n/article.html").contains("hub-symbol card-emblem"));

    // The files for crawlers and language models.
    let robots = site.page("robots.txt");
    assert!(robots.contains("Sitemap: https://example.org/dlt/sitemap.xml"));
    // A search engine is sent to the pages and not to their copies, and everybody else may
    // fetch all of it.
    let (search, others) = robots.split_once("User-agent: *\n").unwrap();
    assert!(
        search.contains("User-agent: Googlebot\n") && search.contains("Disallow: /dlt/*.md$\n"),
        "{robots}"
    );
    assert!(others.starts_with("Allow: /\n") && !others.contains("Disallow"), "{robots}");
    let manifest: serde_json::Value = serde_json::from_str(&site.page("site.webmanifest")).unwrap();
    assert_eq!(manifest["name"], "Test");
    for icon in manifest["icons"].as_array().unwrap() {
        assert!(site.dir.join("out").join(icon["src"].as_str().unwrap()).is_file(), "{icon}");
    }
    assert!(site.dir.join("out/assets/card.png").is_file() && site.dir.join("out/assets/icon-180.png").is_file());
    let index = site.page("llms.txt");
    assert!(index.contains("https://example.org/dlt/llms-full.txt") && index.contains("## Contributing") && index.contains("AGENTS.md"));
    // An agent is told that it needs no Rust, and that a contribution may be small.
    assert!(index.contains("`./dlt check`") && index.contains("one word long"));
    let whole = site.page("llms-full.txt");
    assert!(whole.contains("# Article\n\nPage: https://example.org/dlt/wiki/article/\nMarkdown: https://example.org/dlt/wiki/article.md"));
    assert!(whole.contains("Introduction.") && whole.contains("The **margin** is a distance."));
    // The search finds the pages that the site builds itself.
    assert!(site.page("search.json").contains("\"title\":\"Recent changes\""));

    // A site without a sidebar of its own lists its pages all the same.
    let plain = Site::new("discovery-plain");
    let page = plain.page("wiki/article/index.html");
    assert!(part(&page, "<nav class=\"sidebar\"", "</nav>").contains("<h2>The wiki</h2>"));
    // And one that does not know its address claims none.
    assert!(!page.contains("rel=\"canonical\"") && !page.contains("application/ld+json"));
}

#[test]
fn the_site_says_where_each_statement_holds_part_by_part() {
    let site = Site::new("conditions");
    site.write(
        "hubs/Networks.md",
        "---\ntype: hub\nsummary: Architectures.\nlists: architecture\n---\n- [[Deep nets]] — an architecture.\n",
    );
    // Gaussian inputs are isotropic inputs, and both are conditions on the data. The paper has
    // standing assumptions, a named set of two conditions.
    site.write(
        "assumptions/Gaussian inputs.md",
        "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nimplies: [\"[[Isotropic inputs]]\"]\nreview: draft\n---\nThe inputs are standard normal.\n",
    );
    site.write(
        "assumptions/Isotropic inputs.md",
        "---\ntype: assumption\naxis: data\nsummary: Inputs are isotropic.\nreview: draft\n---\nThe covariance of the inputs is the identity.\n",
    );
    site.write(
        "assumptions/Small steps.md",
        "---\ntype: assumption\naxis: algorithm\nsummary: Steps are small.\nreview: draft\n---\nThe learning rate is small.\n",
    );
    site.write(
        "assumptions/Bounded run.md",
        "---\ntype: assumption\naxis: trajectory\nsummary: The run is bounded.\nreview: draft\n---\nThe parameters stay bounded.\n",
    );
    site.write(
        "assumptions/Standing setup.md",
        "---\ntype: assumption\nsummary: What the paper assumes throughout.\nreview: draft\n---\nThe paper assumes [[small steps]] and a [[bounded run]] throughout.\n",
    );
    site.write(
        "results/Main theorem.md",
        &(RESULT.replace("review:", "independent-of: [initialization]\nreview:")
            + "With [[Gaussian inputs]] and the [[standing setup]], the [[risk]] is small.\n\n## Proof\n\nBy the [[key lemma]].\n"),
    );
    site.write(
        "results/An observation.md",
        &(RESULT.replace("rigor: proved", "rigor: empirical").replace(
            "review:",
            "assumes: [\"[[Isotropic inputs]]\"]\narchitectures: [\"[[Deep nets]]\"]\nunreported: [initialization]\nabout: [\"[[Article]]\"]\nreview:",
        ) + "Deep nets do it too.\n"),
    );
    site.build("out", None);

    // The page of a theorem: a row for each part of the setup.
    let page = site.page("wiki/main-theorem/index.html");
    let table = part(&page, "id=\"setting\"", "</section>");
    assert!(table.contains("by the part of the setup that each restricts."), "{table}");
    let rows: Vec<&str> = part(table, "<tbody>", "</tbody>").split("<tr").skip(1).collect();
    assert_eq!(rows.len(), 8, "{table}");
    let row = |name: &str| -> &str {
        rows.iter()
            .find(|row| row.contains(&format!(">{name}</a></th>")))
            .unwrap_or_else(|| panic!("no row {name}: {table}"))
    };
    assert!(row("Data").contains(">Gaussian inputs</a>"), "{}", row("Data"));
    assert!(row("Data").contains("href=\"../../conditions/data/\""), "{}", row("Data"));
    // A condition of the named set says through which note the theorem holds under it.
    assert!(
        row("Algorithm").contains(">Small steps</a>")
            && row("Algorithm").contains("(through <a")
            && row("Algorithm").contains(">Standing setup</a>)"),
        "{}",
        row("Algorithm")
    );
    assert!(row("Initialization").contains("<strong>Any.</strong>"), "{}", row("Initialization"));
    assert!(
        row("Target").contains("Not recorded.") && row("Target").contains("class=\"unrecorded\""),
        "{}",
        row("Target")
    );
    // What it assumes about the run is no part of the setup, and the page says what that means.
    assert!(
        row("About the run").contains(">Bounded run</a>") && row("About the run").contains("conditional on this"),
        "{}",
        row("About the run")
    );
    assert!(table.contains("is a gap in this page and no claim"), "{table}");
    // The page of an observation: the setups that were tried, the sizes it was run at, and what
    // its source does not report.
    let page = site.page("wiki/an-observation/index.html");
    let table = part(&page, "id=\"setting\"", "</section>");
    assert!(table.contains("The setups in which this was observed"), "{table}");
    assert!(
        table.contains(">Isotropic inputs</a>") && table.contains(">Deep nets</a>"),
        "{table}"
    );
    assert!(
        table.contains("Not reported by the source.") && table.contains("The sizes at which the experiment was run."),
        "{table}"
    );
    // A definition claims nothing and has no such table.
    assert!(!site.page("wiki/risk/index.html").contains("id=\"setting\""));

    // The article of a subject: its statements by the part of the setup, a row for each
    // condition and a column for how a statement is known. The theorem is the first of the
    // list under the table and the observation the second.
    let page = site.page("wiki/article/index.html");
    let table = part(&page, "id=\"parts\"", "</section>");
    // The selector is a progressive enhancement. Its options carry the same numbers
    // as the table, even for inherited assumptions and planned architectures.
    let filter = part(table, "id=\"parts-filter\" hidden", "</select>");
    assert!(filter.contains("<optgroup label=\"Data\">"), "{filter}");
    for (key, number) in [
        ("gaussian-inputs", 1),
        ("isotropic-inputs", 2),
        ("small-steps", 1),
        ("deep-nets", 2),
    ] {
        assert!(
            filter.contains(&format!("value=\"{key}\" data-statements=\"{number}\"")),
            "{filter}"
        );
    }
    assert_eq!(filter.matches("data-statements=").count(), 4, "{filter}");
    assert!(!filter.contains("Initialization") && !filter.contains("Regime"), "{filter}");
    let list = part(table, "<ol", "</ol>");
    assert!(
        list.find(">Main theorem</a>").unwrap() < list.find(">An observation</a>").unwrap(),
        "{list}"
    );
    let rows: Vec<&str> = part(table, "<tbody>", "</tbody>").split("<tr").skip(1).collect();
    let row = |name: &str| -> &str {
        rows.iter()
            .find(|row| row.contains(&format!(">{name}</")))
            .unwrap_or_else(|| panic!("no row {name}: {table}"))
    };
    let (first, second) = (">1</a>", ">2</a>");
    assert!(
        row("Gaussian inputs").contains(first) && !row("Gaussian inputs").contains(second),
        "{}",
        row("Gaussian inputs")
    );
    assert!(
        row("Isotropic inputs").contains(second) && !row("Isotropic inputs").contains(first),
        "{}",
        row("Isotropic inputs")
    );
    assert!(row("Deep nets").contains(second), "{}", row("Deep nets"));
    // The first row of a part names the part, and a part ends with what names no condition.
    assert!(
        row("Gaussian inputs").contains("href=\"../../conditions/data/\""),
        "{}",
        row("Gaussian inputs")
    );
    assert!(row("The sizes of the experiment").contains(second), "{table}");
    assert!(row("Not reported by the source").contains(second), "{table}");
    assert!(row("Any").contains(first), "{table}");
    assert!(table.contains("is a gap in the page of the statement"), "{table}");
    // A statement has no such table: it has its own.
    assert!(!site.page("wiki/main-theorem/index.html").contains("id=\"parts\""));

    // The page of a condition lists what holds under it, by how it is known; the page of a
    // named set does too.
    let page = site.page("wiki/gaussian-inputs/index.html");
    let holds = part(&page, "id=\"holds\"", "</section>");
    assert!(holds.contains(">Proved</h3>") && holds.contains(">Main theorem</a>"), "{holds}");
    assert!(!holds.contains(">An observation</a>"), "{holds}");
    let page = site.page("wiki/small-steps/index.html");
    let holds = part(&page, "id=\"holds\"", "</section>");
    assert!(holds.contains(">Main theorem</a>") && holds.contains("(through <a"), "{holds}");
    let page = site.page("wiki/standing-setup/index.html");
    assert!(
        part(&page, "id=\"holds\"", "</section>").contains("this set of conditions"),
        "{page}"
    );

    // The page of a part of the setup: the weaker condition above the stronger, each with
    // what holds under it, and the statements that name no condition there.
    let page = site.page("conditions/data/index.html");
    assert!(
        page.contains("<title>Conditions on the data"),
        "{}",
        part(&page, "<title>", "</title>")
    );
    let tree = part(&page, "class=\"condition-tree top\"", "</article>");
    let (weak, strong) = (
        tree.find(">Isotropic inputs</a>").unwrap(),
        tree.find(">Gaussian inputs</a>").unwrap(),
    );
    assert!(weak < strong, "{tree}");
    assert_eq!(tree.matches("<ul class=\"condition-tree\">").count(), 1, "{tree}");
    assert!(
        tree.contains("1 statement: <span class=\"how how-empirical\">1 empirical</span>"),
        "{tree}"
    );
    assert!(tree.contains("The page does not record it yet: 1 statement"), "{tree}");
    let page = site.page("conditions/initialization/index.html");
    assert!(page.contains("The wiki holds no such condition yet."), "{page}");
    assert!(
        page.contains("Hold whatever is chosen there: 1 statement") && page.contains("The source does not report it: 1 statement"),
        "{page}"
    );
    let page = site.page("conditions/trajectory/index.html");
    assert!(
        page.contains("<title>Assumptions about the run") && page.contains(">Bounded run</a>"),
        "{page}"
    );
    assert!(!page.contains("id=\"without\""), "{page}");

    // The page "Conditions": the parts with their numbers, and the named sets.
    let page = site.page("conditions/index.html");
    let rows: Vec<&str> = part(&page, "<tbody>", "</tbody>").split("<tr").skip(1).collect();
    assert_eq!(rows.len(), 8, "{page}");
    let numbers = |row: &str| -> Vec<String> {
        row.split("<td class=\"number\">")
            .skip(1)
            .map(|cell| cell[..cell.find('<').unwrap()].to_string())
            .collect()
    };
    // Data: two conditions, two statements under one, none for any, one that does not say.
    assert_eq!(numbers(rows[0]), ["2", "2", "0", "1"], "{}", rows[0]);
    assert_eq!(numbers(rows[3]), ["0", "0", "1", "1"], "{}", rows[3]);
    assert_eq!(numbers(rows[7]), ["1", "1", "", ""], "{}", rows[7]);
    assert!(part(&page, "id=\"named\"", "</article>").contains(">Standing setup</a>"), "{page}");
    assert!(
        page.contains("<strong>0</strong> of them say how they stand to every part"),
        "{page}"
    );
    // The page is in the list of pages of the site, and the pack of a statement has its table.
    assert!(site.page("index.html").contains("href=\"conditions/\""));
    let pack = site.page("wiki/main-theorem.pack.md");
    assert!(
        pack.contains("# Where the statement holds") && pack.contains("| data | [[Gaussian inputs]] |"),
        "{pack}"
    );
    assert!(
        pack.contains("| initialization | any: the statement does not depend on it |"),
        "{pack}"
    );
}

#[test]
fn an_article_says_which_statements_show_its_subject_and_which_exclude_it() {
    let site = Site::new("claims");
    site.write(
        "hubs/Phenomena.md",
        "---\ntype: hub\nsummary: Phenomena.\nlists: phenomenon\n---\n- [[Peak]] — a peak in the risk.\n",
    );
    site.write(
        "phenomena/Peak.md",
        "---\ntype: phenomenon\nsummary: A peak in the risk.\nstatus: established\nhome: [\"[[Phenomena]]\"]\nreview: draft\n---\nThe risk has a peak.\n",
    );
    site.write(
        "assumptions/Gaussian inputs.md",
        "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nreview: draft\n---\nThe inputs are standard normal.\n",
    );
    site.write(
        "assumptions/Tuned penalty.md",
        "---\ntype: assumption\naxis: objective\nsummary: The penalty is tuned.\nreview: draft\n---\nThe penalty is the best one.\n",
    );
    site.write(
        "results/Main theorem.md",
        &(RESULT.replace(
            "review:",
            "shows: [\"[[Peak]]\"]\nexplains: [\"[[Peak]]\"]\nquantity: [\"[[Risk]]\"]\nreview:",
        ) + "With [[Gaussian inputs]], the [[risk]] has a peak.\n\n## Proof\n\nBy the [[key lemma]].\n"),
    );
    site.write(
        "results/No peak.md",
        &(RESULT.replace(
            "review:",
            "assumes: [\"[[Tuned penalty]]\", \"[[Gaussian inputs]]\"]\nexcludes: [\"[[Peak]]\"]\nreview:",
        ) + "With the [[tuned penalty]] the [[risk]] has no peak.\n"),
    );
    site.build("out", None);

    // The table of the phenomenon by the part of the setup: the theorem that shows it is the
    // first statement of the list and the one that excludes it the second, and the table sets
    // the second apart.
    let page = site.page("wiki/peak/index.html");
    let table = part(&page, "id=\"parts\"", "</section>");
    // A condition can lead both to a proof of a peak and to one that excludes it.
    let filter = part(table, "id=\"parts-filter\"", "</select>");
    assert!(filter.contains("value=\"gaussian-inputs\" data-statements=\"1 2\""), "{filter}");
    assert!(filter.contains("value=\"tuned-penalty\" data-statements=\"2\""), "{filter}");
    let rows: Vec<&str> = part(table, "<tbody>", "</tbody>").split("<tr").skip(1).collect();
    let row = |name: &str| -> &str {
        rows.iter()
            .find(|row| row.contains(&format!(">{name}</a></td>")))
            .unwrap_or_else(|| panic!("no row {name}: {table}"))
    };
    assert!(
        row("Gaussian inputs").contains(">1</a>") && row("Gaussian inputs").contains("not: ") && row("Gaussian inputs").contains(">2</a>"),
        "{}",
        row("Gaussian inputs")
    );
    let excluded = part(row("Tuned penalty"), "class=\"part-excludes\"", "</span>");
    assert!(
        excluded.contains("not: ") && excluded.contains(">2</a>"),
        "{}",
        row("Tuned penalty")
    );
    assert!(table.contains("says that the subject does not occur in its setting"), "{table}");
    let list = part(table, "<ol", "</ol>");
    let (first, second) = list.split_once(">No peak</a>").expect("the second statement is in the list");
    assert!(
        first.contains(">shows it</span>") && first.contains(">explains it</span>") && !first.contains("excludes it"),
        "{list}"
    );
    assert!(second.contains(">excludes it</span>") && !second.contains("shows it"), "{list}");
    // The table of what is known says it too, so that a proof that the phenomenon does not
    // occur is not read as a proof of it.
    let known = part(&page, "id=\"known\"", "</section>");
    let (_, after) = known.split_once(">No peak</a>").expect("the statement is in the table");
    assert!(after.contains(">excludes it</span>"), "{known}");
    assert_eq!(known.matches("excludes it").count(), 1, "{known}");
    // The page of the phenomenon names both statements, and the page of the quantity the one
    // that determines it.
    assert!(page.contains("Shown by") && page.contains("Excluded by"), "{page}");
    assert!(site.page("wiki/risk/index.html").contains("Statements about this quantity"));
}

#[test]
fn the_catalogue_shows_each_family_in_a_table_and_each_entry_with_its_properties() {
    let site = Site::new("catalogue");
    let entry = |family: &str, axis: &str| {
        format!(
            "---\ntype: definition\nkind: object\nfamily: {family}\nsummary: An entry.\n{axis}source: \"[[smith2020result]]\"\nreview: draft\n"
        )
    };
    site.write(
        "definitions/Ramp.md",
        &(entry("activation", "axis: architecture\n")
            + "formula: \"\\\\max(0, z)\"\nsmooth: no\n---\nThe **ramp** keeps positive inputs.\n"),
    );
    site.write(
        "definitions/Model A.md",
        &(entry("trained-model", "")
            + "released: \"2024-12\"\nparameters: 6.71e11\nlayers: 61\nactivation: \"[[Ramp]]\"\nconfig: https://example.org/a/config.json\n---\nThe **model A** is a trained model.\n"),
    );
    site.write(
        "definitions/Model B.md",
        &(entry("trained-model", "") + "parameters: 7e9\nlayers: 32\n---\nThe **model B** is a trained model.\n"),
    );
    site.write("results/Model A trains fast.md", &format!("{RESULT}[[Model A]] trains fast.\n"));
    site.build("out", None);

    // The box of an entry: its family, and every property of the family in its groups, with a
    // dash where the entry gives nothing.
    let page = site.page("wiki/model-a/index.html");
    let family = part(&page, "<div class=\"infobox-family\">", "</aside>");
    for group in [
        "Release",
        "Size",
        "Attention",
        "Feed-forward",
        "Residual stream",
        "Pretraining",
        "Post-training",
    ] {
        assert!(family.contains(&format!("<h3>{group}</h3>")), "{group}: {family}");
    }
    assert!(family.contains(">Parameters</dt><dd>671 B</dd>"), "{family}");
    assert!(family.contains(">Layers</dt><dd>61</dd>"));
    assert!(family.contains(">Vocabulary</dt><dd class=\"missing\" title=\"Not given\">—</dd>"));
    assert!(family.contains("href=\"../../wiki/ramp/\""), "{family}");
    assert!(family.contains("<a class=\"external\" href=\"https://example.org/a/config.json\">example.org</a>"));
    assert!(page.contains("href=\"../../catalogue/trained-model/\">Trained models</a>"));
    assert!(page.contains("badge-family"));
    // The statements that name it are its findings.
    let about = part(&page, "id=\"about-it\"", "</section>");
    assert!(about.contains("href=\"../../wiki/model-a-trains-fast/\""), "{about}");
    // What the model is built from, the activation lists as what it is used in.
    let ramp = site.page("wiki/ramp/index.html");
    assert!(part(&ramp, "<dt>Used in</dt>", "</dd>").contains("Model A"), "{ramp}");
    assert!(ramp.contains("class=\"katex\""));

    // The page of the catalogue lists the families with their entries counted.
    let index = site.page("catalogue/index.html");
    assert!(index.contains("href=\"../catalogue/trained-model/\">Trained models</a>"), "{index}");
    assert!(part(&index, "Trained models</a>", "</tr>").contains("<td class=\"num\">2</td>"));
    // The table of a family: a row for each entry, a column for each property in its groups,
    // which sorts and compares.
    let table = site.page("catalogue/trained-model/index.html");
    assert!(table.contains("<table class=\"sortable catalogue-table\" id=\"catalogue-table\" data-family=\"trained-model\">"));
    assert!(table.contains("<th scope=\"colgroup\" colspan=\"11\">Size</th>"), "{table}");
    let row = part(&table, "<tr data-slug=\"model-a\"", "</tr>");
    assert!(
        row.contains("data-sort=\"671000000000\" data-value=\"671000000000\">671 B</td>"),
        "{row}"
    );
    assert!(row.contains("<td class=\"num\" data-sort=\"1\">1</td>"), "{row}");
    assert!(table.contains("<tr data-slug=\"model-b\" data-name=\"Model B\">"));
    assert!(table.contains("id=\"catalogue-compare\" hidden"));
    assert!(site.page("catalogue/activation/index.html").contains("<tr data-slug=\"ramp\""));
    // Programs read the family and the values of an entry.
    let graph = site.page("graph.json");
    assert!(graph.contains("\"family\":\"trained-model\""));
    assert!(graph.contains("\"parameters\":671000000000.0"), "{graph}");
}

#[test]
fn each_paper_links_to_the_right_spelling_and_each_embed_has_its_own_address() {
    let site = Site::new("fragments");
    let theorem = fs::read_to_string(site.dir.join("wiki/results/Main theorem.md")).unwrap();
    site.write(
        "results/Main theorem.md",
        &theorem.replace("type: result", "type: result\naliases: [Earlier theorem]"),
    );
    let paper = fs::read_to_string(site.dir.join("wiki/papers/smith2020result.md")).unwrap();
    site.write(
        "papers/smith2020result.md",
        &paper.replace("Ann Smith", "José Garcia, Jose Garcia, 李明, 王兰"),
    );
    let article = fs::read_to_string(site.dir.join("wiki/concepts/Article.md")).unwrap();
    site.write(
        "concepts/Article.md",
        &(article + "\n## Example\n\n![[Main theorem]]\n\n## Example 2\n\nAgain.\n\n## Example\n\nMore.\n\n## References\n\nSee [[smith2020result]].\n"),
    );
    site.build("out", None);

    let paper = site.page("wiki/smith2020result/index.html");
    let letter = site.page("authors/g/index.html");
    // Both names fold to the same address, and the original link still points to
    // the first in the index even where the paper lists them in the opposite order.
    for (given, id) in [("Jose", "jose-garcia"), ("José", "jose-garcia--2")] {
        assert!(paper.contains(&format!("href=\"../../authors/g/#{id}\">{given} Garcia</a>")));
        assert_eq!(letter.matches(&format!("id=\"{id}\"")).count(), 1);
        assert!(letter.contains(&format!("id=\"{id}\"><span class=\"author-name\">Garcia, {given}</span>")));
    }
    let other = site.page("authors/other/index.html");
    for name in ["李明", "王兰"] {
        let before = paper.split_once(&format!("\">{name}</a>")).unwrap().0;
        let id = before.rsplit_once("authors/other/#").unwrap().1;
        assert!(!id.is_empty());
        assert_eq!(other.matches(&format!("id=\"{id}\"")).count(), 1);
        assert!(other.contains(&format!("id=\"{id}\"><span class=\"author-name\">{name}</span>")));
    }
    let article = site.page("wiki/article/index.html");
    for id in [
        "stmt-main-theorem",
        "stmt-main-theorem-2",
        "stmt-earlier-theorem",
        "example",
        "example-2",
        "example-3",
        "references",
        "references--cited",
    ] {
        assert_eq!(article.matches(&format!("id=\"{id}\"")).count(), 1, "{id}");
    }
    assert!(article.contains("href=\"#example-3\">Example</a>"));
    assert!(article.contains("id=\"stmt-main-theorem\"><span id=\"stmt-earlier-theorem\"></span>"));
    assert!(article.contains("id=\"references\">References</h2>"));
    assert!(article.contains("id=\"references--cited\">Cited papers</h2>"));
}

#[test]
fn a_list_of_everything_is_divided_and_its_entries_are_lean() {
    let site = Site::new("lists");
    // A paper with more authors than an entry of the bibliography names. One of them has
    // letters that the script of the page does not fold.
    let authors: Vec<String> = (0..9)
        .map(|k| format!("Given{k} Family{k}"))
        .chain([
            "Søren Østby".to_string(),
            "Bo Young".to_string(),
            "Li 明".to_string(),
            "Agent 007".to_string(),
        ])
        .collect();
    site.write(
        "papers/family2021many.md",
        &format!(
            "---\ntype: paper\ntitle: \"Many hands\"\nauthors: [{}]\nyear: 2021\narxiv: \"2101.00001\"\nsummary: A paper by many.\nreview: draft\n---\nText.\n",
            authors.join(", ")
        ),
    );
    site.write(
        "hubs/Topic.md",
        "---\ntype: hub\nsummary: A hub.\nsymbol: '\\tau'\n---\n- [[Article]] — an article.\n- [[Planned page]] — to be written.\n- [[family2021many]] — a paper.\n",
    );
    site.build("out", None);
    let body = |page: &str| part(&site.page(page), "<div class=\"body\">", "</article>").to_string();

    // The author index names the letters, and each letter has a page with its authors.
    let index = body("authors/index.html");
    assert!(index.contains("14 authors"), "{index}");
    assert!(
        index.contains("<a href=\"../authors/f/\"><strong>F</strong></a> <span class=\"count\">(9)</span>"),
        "{index}"
    );
    assert!(index.contains("Family0, Given0 to Family8, Given8"), "{index}");
    assert!(!index.contains("id=\"ann-smith\""), "{index}");
    let letter = body("authors/s/index.html");
    assert!(
        letter.contains("<li id=\"ann-smith\"><span class=\"author-name\">Smith, Ann</span>"),
        "{letter}"
    );
    assert!(
        letter.contains(
            "<a class=\"wikilink cite\" href=\"../../wiki/smith2020result/\">Smith 2020</a><span class=\"gloss\"> — A result</span>"
        ),
        "{letter}"
    );
    assert!(
        letter.contains("<strong aria-current=\"page\">S</strong>") && letter.contains("href=\"../../authors/f/\""),
        "{letter}"
    );
    // A name is under the letter that an index sorts it by.
    assert!(body("authors/o/index.html").contains("Østby, Søren"));
    // Names that begin with no letter share one page, wherever they sort.
    let other = body("authors/other/index.html");
    assert!(other.contains("007, Agent") && other.contains("明, Li"), "{other}");
    assert_eq!(index.matches("href=\"../authors/other/\"").count(), 1, "{index}");
    // A paper names its authors with the page that lists each.
    let paper = site.page("wiki/smith2020result/index.html");
    assert!(
        paper.contains("<a class=\"author\" href=\"../../authors/s/#ann-smith\">Ann Smith</a>"),
        "{paper}"
    );

    // An entry of the bibliography names eight authors and keeps the others, and the words
    // with letters that the script does not fold, for the search. It links no author, and a
    // hub without its symbol.
    let bibliography = body("bibliography/index.html");
    let entry = part(&bibliography, "id=\"family2021many\"", "</li>");
    assert!(entry.contains("Given7 Family7, and 5 more (2021)."), "{entry}");
    assert!(
        entry.contains("data-more=\"given8 family8 soren ostby bo young li 明 agent 007\""),
        "{entry}"
    );
    assert!(
        entry.contains(" · <a class=\"wikilink\" href=\"../wiki/topic/\">Topic</a>"),
        "{entry}"
    );
    let entry = part(&bibliography, "id=\"smith2020result\"", "</li>");
    assert!(entry.contains("<div class=\"bib-ref\">Ann Smith (2020). "), "{entry}");
    assert!(!entry.contains("data-more") && !entry.contains("data-text"), "{entry}");
    assert!(
        !bibliography.contains("class=\"author\"") && !bibliography.contains("link-symbol"),
        "{bibliography}"
    );

    // The page of all pages names the types, and each type has a page with its notes.
    let all = body("all/index.html");
    assert!(
        all.contains("<a href=\"../all/result/\"><strong>Results</strong></a> <span class=\"count\">(2)</span>"),
        "{all}"
    );
    assert!(!all.contains("main-theorem"), "{all}");
    let results = site.page("all/result/index.html");
    assert!(results.contains("<h1 class=\"page-title\">All results</h1>"), "{results}");
    assert!(
        results.contains("href=\"../../wiki/main-theorem/\">Main theorem</a><span class=\"gloss\"> — A result.</span>"),
        "{results}"
    );
    assert!(results.contains("<a href=\"../../all/\">All pages</a>"), "{results}");
    assert!(
        site.page("wiki/main-theorem/index.html")
            .contains("<a href=\"../../all/result/\">Results</a>")
    );

    // The list of planned pages names a hub without its symbol.
    let wanted = body("wanted/index.html");
    assert!(
        wanted.contains("Listed on <a class=\"wikilink\" href=\"../wiki/topic/\">Topic</a>"),
        "{wanted}"
    );
    assert!(!wanted.contains("link-symbol"), "{wanted}");
}

#[test]
fn a_page_carries_nothing_that_every_page_would_carry_again() {
    let site = Site::new("weight");
    // A statement long enough that its preview would be a page of its own.
    let long = "The term $a_k$ is small. ".repeat(400);
    site.write(
        "results/Long theorem.md",
        &(RESULT.replace("summary: A result.", "summary: A long result.")
            + "> [!notation]\n> - $a_k$ — a term.\n> - $k$ — an index.\n\n"
            + &long
            + "\n"),
    );
    let cfg = Config {
        nav: vec![NavSection {
            title: "Questions".to_string(),
            items: vec![NavItem::Note("Topic".to_string())],
        }],
        ..site.config()
    };
    site.build_as(&cfg, "out", None);
    let sidebar = |page: &str| part(page, "<nav class=\"sidebar\"", "</nav>").to_string();
    // An article shows the hubs with their symbols. A statement and a paper show the names
    // alone, and no entry has a tooltip.
    let article = sidebar(&site.page("wiki/article/index.html"));
    assert!(article.contains("nav-symbol") && article.contains(">Topic</a>"), "{article}");
    for page in [
        "wiki/main-theorem/index.html",
        "wiki/risk/index.html",
        "wiki/smith2020result/index.html",
    ] {
        let sidebar = sidebar(&site.page(page));
        assert!(
            sidebar.contains(">Topic</a>") && !sidebar.contains("nav-symbol"),
            "{page}: {sidebar}"
        );
        assert!(!sidebar.contains("title="), "{page}: {sidebar}");
    }
    assert!(!article.contains("title="), "{article}");
    // A link to a note does not repeat the note's summary: the preview shows it. A citation
    // says which paper it is.
    let page = site.page("wiki/main-theorem/index.html");
    assert!(
        page.contains("<a href=\"../../wiki/key-lemma/\" class=\"wikilink\">key lemma</a>"),
        "{page}"
    );
    assert!(
        page.contains("<a class=\"wikilink\" href=\"../../wiki/gaussian-inputs/\">Gaussian inputs</a>"),
        "{page}"
    );
    assert!(!page.contains("title=\"Inputs are Gaussian.\""));
    assert!(
        page.contains("<a class=\"wikilink cite\" href=\"../../wiki/smith2020result/\" title=\"A result\">"),
        "{page}"
    );
    // The preview of a short statement is the statement, and that of a long one its summary.
    let short = site.page("cards/n/main-theorem.html");
    assert!(short.contains("class=\"card-body\"") && short.contains("is small."), "{short}");
    let card = site.page("cards/n/long-theorem.html");
    assert!(
        !card.contains("class=\"card-body\"") && card.contains("<p class=\"card-summary\">A long result.</p>"),
        "{card}"
    );
    assert!(card.len() < 2000, "{}", card.len());
    // The index of symbols counts the symbols of single notes and leaves each to its note.
    let symbols = site.page("symbols/index.html");
    assert!(symbols.contains("2 symbols are declared by a single note, in 1 note."), "{symbols}");
    assert!(!symbols.contains("a term."), "{symbols}");
    assert!(site.page("wiki/long-theorem/index.html").contains("a term."));
    assert!(symbols.contains("href=\"../symbols.md\""));
    assert!(
        site.page("symbols.md")
            .contains("## Long theorem\n\n- $a_k$ — a term.\n- $k$ — an index.\n")
    );
    // What programs read has no spaces for a reader.
    assert!(site.page("graph.json").starts_with("{\""));
    // The build can say what it wrote and which kind of file takes the room.
    let weight = dlt_site::site::weigh(&site.dir.join("out")).unwrap();
    assert_eq!(weight.files, weight.parts.iter().map(|part| part.1).sum::<u64>());
    assert_eq!(weight.bytes, weight.parts.iter().map(|part| part.2).sum::<u64>());
    assert!(weight.parts.windows(2).all(|pair| pair[0].2 >= pair[1].2));
    let of = |kind: &str| weight.parts.iter().find(|part| part.0 == kind).map(|part| part.1).unwrap_or(0);
    assert!(of("pages of notes") >= 8, "{:?}", weight.parts);
    assert!(of("previews shown on hover") >= 8, "{:?}", weight.parts);
    assert_eq!(of("notes as Markdown"), of("notes as Markdown").max(8), "{:?}", weight.parts);
    assert!(weight.bytes < dlt_site::site::SITE_MOST);
}

#[test]
fn a_wiki_without_a_hub_of_open_problems_has_a_page_for_what_is_open() {
    let site = Site::new("open-page");
    site.write(
        "conjectures/A guess.md",
        "---\ntype: conjecture\nsummary: A guess.\nstatus: open\nprovenance: published\nsource: \"[[smith2020result]]\"\nlocator: \"Conjecture 1\"\nreview: draft\n---\nThe [[risk]] vanishes.\n",
    );
    site.build("out", None);
    let page = site.page("open/index.html");
    assert!(page.contains("<h1 class=\"page-title\">Open problems</h1>"), "{page}");
    assert!(page.contains("No open problem has an article yet."), "{page}");
    assert!(part(&page, "id=\"conjectures\"", "id=\"not-proved\"").contains(">A guess</a>"));
    assert!(page.contains("type=\"text/markdown\" title=\"This page as Markdown\" href=\"../open.md\""));
    // The front page, the sidebar and the list of addresses lead to it.
    assert!(site.page("index.html").contains("href=\"open/\""));
    let side = part(&page, "<nav class=\"sidebar\"", "</nav>").to_string();
    assert!(side.contains("href=\"../open/\"") && side.contains(">Open problems</a>"), "{side}");
    assert!(site.page("search.json").contains("\"address\":\"open/\""));
}
