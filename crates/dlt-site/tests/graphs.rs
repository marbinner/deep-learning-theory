//! The drawings of the graph end to end: a small vault on disk, built into a site.

use std::fs;
use std::path::PathBuf;

use dlt_core::analyze::analyze;
use dlt_core::config::Config;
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
            "---\ntype: hub\nsummary: A hub.\n---\n- [[Article]] — an article.\n",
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
            "---\ntype: definition\naliases: [Expected loss, RISK, Population risk]\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected loss.\n",
        );
        site.write(
            "definitions/Margin.md",
            "---\ntype: definition\nsummary: A distance.\nreview: draft\n---\nThe **margin** is a distance.\n",
        );
        site.write(
            "assumptions/Gaussian inputs.md",
            "---\ntype: assumption\nsummary: Inputs are Gaussian.\nreview: draft\n---\nThe inputs are standard normal.\n",
        );
        site.build("out", None);
        site
    }

    /// Builds the site into a directory of its own, with or without the module of the figures.
    fn build(&self, out: &str, module: Option<&[u8]>) {
        let cfg = Config {
            title: "Test".to_string(),
            tagline: String::new(),
            base_url: String::new(),
            repo_url: String::new(),
            branch: "main".to_string(),
            vault: "wiki".to_string(),
            nav: Vec::new(),
            root: self.dir.clone(),
            file: "site.yaml".to_string(),
        };
        let vault = Vault::load(&self.dir.join("wiki"), "wiki").unwrap();
        let an = analyze(&cfg, &vault);
        dlt_site::site::build(&cfg, &vault, &an, &self.dir.join(out), module).unwrap();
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
fn the_graph_shows_every_linked_page_once() {
    let site = Site::new("graph");
    let page = site.page("graph/index.html");
    let svg = part(&page, "<svg class=\"gx\"", "</svg>");
    // Home, the hub, the article, the paper, two results, a definition and an assumption. The
    // definition that nothing links to and the page about the wiki are not in the picture.
    assert_eq!(svg.matches("<a class=\"wikilink gn ").count(), 8, "{svg}");
    assert!(svg.contains("href=\"../wiki/main-theorem/\"") && svg.contains("href=\"../\""));
    assert!(!svg.contains("wiki/margin/") && !svg.contains("wiki/rules/"));
    // A paper is named as it is cited, and every page is coloured by its family.
    assert!(svg.contains("g-paper") && svg.contains(">Smith 2020<"));
    assert!(svg.contains("g-article") && svg.contains("g-statement") && svg.contains("g-hub"));
    // A pair of pages has one line, named by the typed relation where there is one.
    assert_eq!(svg.matches("<line class=\"k-source ").count(), 2);
    assert_eq!(svg.matches("<line class=\"k-proof-uses ").count(), 1);
    assert!(svg.contains("<line class=\"k-link "));
    assert!(!svg.contains("NaN"));
    // A page can be asked for by its topic and by how far it has been checked. The theorem
    // names no topic of its own: it has that of the article that shows it.
    let theorem = part(svg, "href=\"../wiki/main-theorem/\"", ">");
    assert!(theorem.contains("data-topic=\"topic\" data-review=\"draft\""), "{theorem}");
    assert!(part(svg, "href=\"../wiki/smith2020result/\"", ">").contains("data-topic=\"topic\""));
    // With one topic and one state there is nothing to choose between.
    assert!(!page.contains("<select"));
    // The graph has the whole window: a bar with the way back in place of the sidebar. What
    // works the graph is hidden until the script that works it has run.
    assert!(page.contains("<body class=\"view\"") && !page.contains("class=\"sidebar\""));
    assert!(page.contains("<a class=\"view-back\" href=\"../\" data-back>"));
    assert!(page.contains("<form class=\"gx-tools\" hidden>") && page.contains("<div class=\"gx-zoom\" hidden>"));
    assert!(page.contains("<aside class=\"gx-panel\" hidden"));
    assert!(page.contains("href=\"../graph.json\"") && page.contains("href=\"../map/\""));
    // Every other page lists the graph in its sidebar.
    assert!(site.page("map/index.html").contains("href=\"../graph/\""));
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
    // A figure that no page shows has a page all the same, which leads back to the list.
    let unused = site.page("figures/double-descent-random-features/index.html");
    assert!(unused.contains("<a class=\"view-back\" href=\"../\" data-back>") && !unused.contains("What it shows"));
    // The list has every figure, with where it is shown, and the search finds a figure.
    let list = site.page("figures/index.html");
    assert_eq!(list.matches("<figure class=\"widget\"").count(), dlt_figures::all().len());
    assert!(list.contains(&format!("href=\"{id}/\"")) && list.contains("Shown on <a"));
    assert_eq!(list.matches("Shown on ").count(), 1);
    assert!(site.page("search.json").contains(&format!("\"u\":\"figures/{id}/\"")));
    assert!(site.page("wiki/risk/index.html").contains("href=\"../../figures/\""));
}

#[test]
fn the_front_page_shows_the_ways_in_and_the_tools() {
    let site = Site::new("home");
    let page = site.page("index.html");
    // What stands before the first section is the introduction, beside a sketch of the graph.
    let hero = part(&page, "<header class=\"home-hero\">", "</header>");
    assert!(hero.contains("<h1 class=\"home-title\">Test</h1>") && hero.contains("<p class=\"home-lede\">Home.</p>"));
    assert!(hero.contains("See <a ") && hero.contains("<svg class=\"gs\"") && hero.contains("href=\"graph/\""));
    // What is counted: one article, five statements, one paper, the figures.
    for number in [
        "<strong>1</strong> article<",
        "<strong>5</strong> statements<",
        "<strong>1</strong> paper<",
    ] {
        assert!(hero.contains(number), "{number}: {hero}");
    }
    assert!(hero.contains(&format!("<strong>{}</strong> figures<", dlt_figures::all().len())));
    // A list of links with descriptions is a grid of boxes. A box says how much its hub holds.
    let ways = part(&page, "<ul class=\"ways\">", "</ul>");
    assert_eq!(ways.matches("<li>").count(), 1);
    assert!(ways.contains("<span class=\"way-name\"><a href=\"wiki/topic/\""), "{ways}");
    assert!(
        ways.contains("<span class=\"way-words\">a hub, with an <a href=\"wiki/article/\""),
        "{ways}"
    );
    assert!(ways.contains("<span class=\"way-count\">1 page</span>"), "{ways}");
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
        "map/",
        "figures/",
        "bibliography/",
        "symbols/",
        "research/",
        "wanted/",
        "all/",
    ] {
        assert!(
            tools.contains(&format!("<a class=\"tool-name\" href=\"{href}\">")),
            "{href}: {tools}"
        );
    }
    assert!(page.contains("<p>Words.</p>"));
}

#[test]
fn the_map_orders_the_statements_by_what_they_depend_on() {
    let site = Site::new("map");
    let page = site.page("map/index.html");
    let svg = part(&page, "<svg class=\"lm\"", "</svg>");
    assert!(svg.contains("in 3 layers"), "{svg}");
    // All five statements are there, also the one that nothing depends on.
    assert_eq!(svg.matches("<a class=\"wikilink lm-node ").count(), 5);
    let column = |slug: &str| -> f64 {
        let node = part(svg, &format!("href=\"../wiki/{slug}/\""), "</a>");
        part(node, "<rect x=\"", "\" y=").trim_start_matches("<rect x=\"").parse().unwrap()
    };
    assert!(column("risk") < column("key-lemma") && column("key-lemma") < column("main-theorem"));
    assert_eq!(column("gaussian-inputs"), column("risk"));
    // The theorem assumes, uses and uses in its proof; the lemma uses.
    assert_eq!(svg.matches("<path class=\"k-").count(), 4);
    assert!(svg.contains("lm-node g-definition") && svg.contains("lm-node g-assumption"));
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
