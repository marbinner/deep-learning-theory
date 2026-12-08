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
        site.write("Home.md", "---\ntype: home\nsummary: Home.\n---\nSee [[Topic]] and [[Rules]].\n");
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
            "---\ntype: concept\nsummary: An article.\nhome: \"[[Topic]]\"\nstatus: partial\nreview: draft\n---\nIntroduction.\n\n![[Main theorem]]\n",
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
            "---\ntype: definition\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected loss.\n",
        );
        site.write(
            "definitions/Margin.md",
            "---\ntype: definition\nsummary: A distance.\nreview: draft\n---\nThe **margin** is a distance.\n",
        );
        site.write(
            "assumptions/Gaussian inputs.md",
            "---\ntype: assumption\nsummary: Inputs are Gaussian.\nreview: draft\n---\nThe inputs are standard normal.\n",
        );
        let cfg = Config {
            title: "Test".to_string(),
            tagline: String::new(),
            base_url: String::new(),
            repo_url: String::new(),
            branch: "main".to_string(),
            vault: "wiki".to_string(),
            nav: Vec::new(),
            root: site.dir.clone(),
            file: "site.yaml".to_string(),
        };
        let vault = Vault::load(&site.dir.join("wiki"), "wiki").unwrap();
        let an = analyze(&cfg, &vault);
        dlt_site::site::build(&cfg, &vault, &an, &site.dir.join("out"), None).unwrap();
        site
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
    assert!(page.contains("data-zoom=\"wide\""));
    // The page lists the graph in its sidebar and offers the data.
    assert!(page.contains("href=\"../graph/\"") && page.contains("href=\"../graph.json\""));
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
