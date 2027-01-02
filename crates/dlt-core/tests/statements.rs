//! Statement notes and notation end to end: a small vault on disk, loaded and analysed.

use std::fs;
use std::path::PathBuf;

use dlt_core::analyze::{Analysis, NavEntry, Picture, analyze, reading_path};
use dlt_core::config::{Config, NavItem, NavSection};
use dlt_core::model::{LINK_PROPS, NoteType, Severity};
use dlt_core::vault::Vault;

/// A vault in a temporary folder, removed when the test ends.
struct Fixture {
    dir: PathBuf,
}

/// An article names its picture, so that it has one whatever its text holds.
const ARTICLE: &str = "---\ntype: concept\nsummary: An article.\nhome: \"[[Topic]]\"\nstatus: partial\nreview: draft\nimage: double-descent-least-squares\n---\n";
const RESULT: &str = "---\ntype: result\nsummary: A result.\nrigor: proved\nprovenance: published\nsource: \"[[smith2020result]]\"\nlocator: \"Theorem 1\"\nreview: draft\n---\n";

impl Fixture {
    /// A valid vault: one article that embeds a theorem, which rests on a definition, an
    /// assumption and a lemma, and comes from a paper.
    fn new(name: &str) -> Fixture {
        let dir = std::env::temp_dir().join(format!("dlt-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let fixture = Fixture { dir };
        fixture.write("Home.md", "---\ntype: home\nsummary: Home.\n---\nSee [[Topic]].\n");
        fixture.write(
            "hubs/Topic.md",
            "---\ntype: hub\nsummary: A hub.\nsymbol: '\\tau'\n---\n- [[Article]] — an article.\n",
        );
        fixture.write(
            "papers/smith2020result.md",
            "---\ntype: paper\ntitle: \"A result\"\nauthors: [Ann Smith]\nyear: 2020\narxiv: \"2001.00001\"\nsummary: A paper.\nreview: draft\n---\nText.\n",
        );
        fixture.write(
            "concepts/Article.md",
            &format!("{ARTICLE}Introduction.\n\n![[Main theorem]]\n\nDiscussion.\n"),
        );
        fixture.write(
            "results/Main theorem.md",
            &format!("{RESULT}With [[Gaussian inputs]], the [[risk]] is small.\n\n## Proof\n\nBy the [[key lemma]].\n\n## Remarks\n\nSee also [[Article]].\n"),
        );
        fixture.write(
            "results/Key lemma.md",
            &(RESULT
                .replace("rigor: proved\n", "rigor: proved\nkind: lemma\n")
                .replace("Theorem 1", "Lemma 2")
                + "The [[risk]] is bounded.\n"),
        );
        fixture.write(
            "definitions/Risk.md",
            "---\ntype: definition\nkind: quantity\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected loss.\n",
        );
        fixture.write(
            "assumptions/Gaussian inputs.md",
            "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nreview: draft\n---\nThe inputs are standard normal.\n",
        );
        fixture
    }

    fn write(&self, rel: &str, content: &str) {
        let path = self.dir.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn analyze(&self) -> (Vault, Analysis) {
        self.analyze_with(Vec::new())
    }

    /// The analysis of the vault for a site with this sidebar.
    fn analyze_with(&self, nav: Vec<NavSection>) -> (Vault, Analysis) {
        let cfg = Config {
            title: "Test".to_string(),
            tagline: String::new(),
            home_title: None,
            base_url: String::new(),
            repo_url: String::new(),
            branch: "main".to_string(),
            vault: "wiki".to_string(),
            nav,
            doi: None,
            root: self.dir.clone(),
            file: "site.yaml".to_string(),
        };
        let vault = Vault::load(&self.dir, "wiki").unwrap();
        let an = analyze(&cfg, &vault);
        (vault, an)
    }

    /// The codes of all diagnostics, errors and warnings alike.
    fn codes(&self) -> Vec<&'static str> {
        self.analyze().1.diagnostics.iter().map(|d| d.code).collect()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn index(vault: &Vault, name: &str) -> usize {
    vault.resolve(name).unwrap_or_else(|| panic!("no note named {name}"))
}

#[test]
fn section_links_follow_the_headings_on_the_page_they_name() {
    let fixture = Fixture::new("sections");
    fixture.write(
        "meta/Guide.md",
        "---\ntype: meta\nsummary: A guide.\naliases: [Manual]\n---\n\
         [[#Further reading|here]], [[Main theorem#Proof]] and [the second](#further-reading-2).\n\n\
         ## Further *reading*\n\nSee [[Main theorem#Corollary|the claim]].\n\n\
         ## Further reading\n\nRead [the first](#Further-reading).\n",
    );
    fixture.write(
        "Home.md",
        "---\ntype: home\nsummary: Home.\n---\nSee [[Topic]], [[Manual#Further reading]], [[#Missing]] and [a paper](https://example.org/#Missing).\n",
    );
    let (vault, an) = fixture.analyze();
    let messages: Vec<_> = an.diagnostics.iter().filter(|d| d.code == "missing-section").collect();
    assert_eq!(messages.len(), 3, "{messages:?}");
    for (path, line, id) in [
        ("Home.md", 5, "#missing"),
        ("Guide.md", 10, "#corollary"),
        ("Guide.md", 14, "#Further-reading"),
    ] {
        assert!(
            messages
                .iter()
                .any(|d| d.path.ends_with(path) && d.line == Some(line) && d.message.contains(id)),
            "{messages:?}"
        );
    }
    let guide = index(&vault, "Guide");
    assert_eq!(an.links[guide], [index(&vault, "Main theorem")]);
}

#[test]
fn a_markdown_section_link_with_spaces_will_be_printed_as_text() {
    let fixture = Fixture::new("literal-section");
    fixture.write(
        "meta/Guide.md",
        "---\ntype: meta\nsummary: A guide.\n---\n\
         See [the list](#Two words).\n\n## Two words\n\n\
         Try [[#Two words|the list]] or [the list](#two-words).\n\n\
         Examples: `[text](#Two words)` and `[[#Missing]]`.\n\n\
         ```markdown\n[text](#Two words)\n```\n\n    [text](#Two words)\n",
    );
    let (_, an) = fixture.analyze();
    let messages: Vec<_> = an
        .diagnostics
        .iter()
        .filter(|d| d.code.ends_with("section-link") || d.code == "missing-section")
        .collect();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert_eq!(messages[0].line, Some(5));
    assert!(messages[0].message.contains("[[#Two words]]"));
}

/// Whether the typed link `from --key--> to` exists, and whether it was derived from the text.
fn relation(vault: &Vault, an: &Analysis, from: &str, key: &str, to: &str) -> Option<bool> {
    let (from, to) = (index(vault, from), index(vault, to));
    an.relations
        .iter()
        .find(|r| r.from == from && r.to == to && LINK_PROPS[r.prop].key == key)
        .map(|r| r.derived)
}

#[test]
fn statements_form_a_typed_graph() {
    let fixture = Fixture::new("graph");
    let (vault, an) = fixture.analyze();
    let problems: Vec<String> = an.diagnostics.iter().map(|d| d.to_string()).collect();
    assert!(problems.is_empty(), "{problems:#?}");

    // Declared in the front matter.
    assert_eq!(relation(&vault, &an, "Main theorem", "source", "smith2020result"), Some(false));
    // Read off the statement and the proof.
    assert_eq!(relation(&vault, &an, "Main theorem", "uses", "Risk"), Some(true));
    assert_eq!(relation(&vault, &an, "Main theorem", "assumes", "Gaussian inputs"), Some(true));
    assert_eq!(relation(&vault, &an, "Main theorem", "proof-uses", "Key lemma"), Some(true));
    // A link in the remarks is only a mention.
    assert_eq!(relation(&vault, &an, "Main theorem", "uses", "Key lemma"), None);

    let article = index(&vault, "Article");
    let theorem = index(&vault, "Main theorem");
    assert_eq!(an.embeds[article], vec![theorem]);
    assert_eq!(an.embedded_in[theorem], vec![article]);
    // The article cites what the embedded statement cites.
    assert_eq!(an.cites[article], vec![index(&vault, "smith2020result")]);

    let html = &an.rendered[article].html;
    assert!(html.contains("class=\"statement statement-result rigor-proved\""), "{html}");
    assert!(html.contains("<span class=\"statement-label\">Theorem</span>"), "{html}");
    assert!(html.contains("Smith 2020</a>, Theorem 1"), "{html}");
    assert!(!html.contains("By the"), "only the statement is embedded, not its proof: {html}");
    assert_eq!(vault.notes[index(&vault, "Key lemma")].statement_label(), "Lemma");
}

#[test]
fn the_name_of_a_note_is_short_enough_for_a_path_on_windows() {
    let fixture = Fixture::new("long-name");
    let name = |length: usize| "A result ".to_string() + &"x".repeat(length - 9);
    let result = "---\ntype: result\nsummary: A result.\nrigor: proved\nprovenance: published\nsource: \"[[smith2020result]]\"\nlocator: \"Theorem 1\"\nreview: draft\n---\nIt holds.\n";
    // A name of 150 characters is the longest there is.
    fixture.write(&format!("results/{}.md", name(150)), result);
    assert!(!fixture.codes().contains(&"long-file-name"), "{:?}", fixture.codes());
    fixture.write(&format!("results/{}.md", name(151)), result);
    let (_, an) = fixture.analyze();
    let long: Vec<_> = an.diagnostics.iter().filter(|d| d.code == "long-file-name").collect();
    assert_eq!(long.len(), 1, "{:?}", an.diagnostics);
    assert!(
        long[0].severity == Severity::Error && long[0].message.contains("151 characters"),
        "{:?}",
        long[0]
    );
    // A page that a hub plans will be a file, so its name is held to the same.
    fixture.write(
        "hubs/Topic.md",
        &format!(
            "---\ntype: hub\nsummary: A hub.\nsymbol: '\\tau'\n---\n- [[Article]] — an article.\n- [[{}]] — planned.\n",
            "P".repeat(151)
        ),
    );
    let (_, an) = fixture.analyze();
    assert!(
        an.diagnostics
            .iter()
            .any(|d| d.code == "bad-planned-name" && d.message.contains("at most 150")),
        "{:?}",
        an.diagnostics
    );
}

#[test]
fn a_colon_in_the_list_of_authors_is_no_author() {
    let fixture = Fixture::new("nameless");
    fixture.write(
        "papers/group2022model.md",
        "---\ntype: paper\ntitle: \"A model\"\nauthors:\n  - \"Some Group\"\n  - \":\"\n  - \"Ann Smith\"\nyear: 2022\narxiv: \"2201.00001\"\nsummary: A paper by a group.\nreview: draft\n---\nText.\n",
    );
    let (vault, an) = fixture.analyze();
    let stray: Vec<_> = an.diagnostics.iter().filter(|d| d.code == "nameless-author").collect();
    assert_eq!(stray.len(), 1, "{:?}", an.diagnostics);
    assert!(
        stray[0].severity == Severity::Warning && stray[0].message.contains("\":\""),
        "{:?}",
        stray[0]
    );
    assert_eq!(vault.notes[index(&vault, "group2022model")].authors, ["Some Group", "Ann Smith"]);
}

#[test]
fn results_may_not_be_written_inline() {
    let fixture = Fixture::new("inline");
    fixture.write(
        "concepts/Article.md",
        &format!("{ARTICLE}![[Main theorem]]\n\n> [!theorem] Another ([[smith2020result]])\n> It holds.\n"),
    );
    assert_eq!(fixture.codes(), vec!["inline-statement"]);
}

#[test]
fn embeds_stand_alone_and_name_statements() {
    let fixture = Fixture::new("embeds");
    fixture.write(
        "concepts/Article.md",
        &format!("{ARTICLE}![[Main theorem]]\n\nAs ![[Main theorem]] shows.\n\n![[Topic]]\n\n![[No such note]]\n"),
    );
    assert_eq!(fixture.codes(), vec!["inline-embed", "bad-embed", "unknown-embed"]);

    // A statement links to other statements; it does not embed them.
    let fixture = Fixture::new("nested");
    fixture.write(
        "definitions/Risk.md",
        "---\ntype: definition\nkind: quantity\nsummary: Expected loss.\nreview: draft\n---\nThe risk.\n\n![[Gaussian inputs]]\n",
    );
    assert_eq!(fixture.codes(), vec!["nested-embed"]);
}

#[test]
fn published_results_need_a_source() {
    let fixture = Fixture::new("source");
    fixture.write(
        "results/Key lemma.md",
        "---\ntype: result\nsummary: A result.\nrigor: proved\nprovenance: published\nreview: draft\n---\nThe [[risk]] is bounded.\n",
    );
    assert_eq!(fixture.codes(), vec!["no-source"]);
}

#[test]
fn a_statement_says_how_far_it_has_been_checked_wherever_it_is_shown() {
    const WORDS: &str = "Theorem 1. Under Gaussian inputs the excess risk of the estimator is small with high probability.";
    let state = |html: &str| {
        let from = html.find("<span class=\"statement-state").expect("the statement says its state");
        html[from..html[from..].find("</span>").unwrap() + from].to_string()
    };

    // A draft: the article that shows the theorem says that nobody has compared it.
    let fixture = Fixture::new("state-draft");
    let (vault, an) = fixture.analyze();
    let article = &an.rendered[index(&vault, "Article")].html;
    assert_eq!(
        state(article),
        "<span class=\"statement-state statement-unchecked\" title=\"Nobody has compared this statement with its source yet\">Unchecked"
    );
    // Its own page says so in its head, and the frame does not say it again.
    assert!(!an.rendered[index(&vault, "Main theorem")].html.contains("statement-state"));

    // Checked, with the words it was compared with.
    let checked = RESULT.replace("review: draft\n", "review: source-checked\nchecked-by: Ada <ada@example.org>\n");
    let body = "With [[Gaussian inputs]], the [[risk]] is small.\n";
    let fixture = Fixture::new("state-checked");
    fixture.write(
        "results/Main theorem.md",
        &format!("{checked}{body}\n```quote\n{WORDS}\n```\n\n## Proof\n\nBy the [[key lemma]].\n"),
    );
    let (vault, an) = fixture.analyze();
    assert!(an.diagnostics.is_empty(), "{:?}", an.diagnostics);
    assert!(vault.notes[index(&vault, "Main theorem")].is_checked());
    assert_eq!(
        state(&an.rendered[index(&vault, "Article")].html),
        "<span class=\"statement-state statement-checked\" title=\"Compared with its source by Ada &lt;ada@example.org&gt;\">Checked"
    );

    // Checked, and the words it was compared with are not kept: the paper is one the tool reads.
    let fixture = Fixture::new("state-unquoted");
    fixture.write(
        "results/Main theorem.md",
        &format!("{checked}{body}\n## Proof\n\nBy the [[key lemma]].\n"),
    );
    assert_eq!(fixture.codes(), vec!["checked-without-quote"]);

    // One contributor under two spellings of the name.
    use dlt_core::model::contributor;
    assert_eq!(contributor("Model One 1.0 <one@example.org>"), "model one 1.0");
    assert_eq!(contributor("model one 1.0 (opencode agent)"), "model one 1.0");
    assert_eq!(contributor("Model  One 1.0, run unattended in a tool"), "model one 1.0");
    assert_ne!(contributor("Model One 1.0"), contributor("Model One 1.1"));
}

#[test]
fn a_statement_keeps_the_words_of_its_source() {
    const WORDS: &str = "Theorem 1. Under Gaussian inputs with $n > d$ samples, the excess risk $R - R^\\star$ of the estimator is at most $\\sigma^2 d / n$.";
    let quoted = |words: &str| {
        format!("{RESULT}With [[Gaussian inputs]], the [[risk]] is small.\n\n```quote\n{words}\n```\n\n## Proof\n\nBy the [[key lemma]].\n")
    };

    // The words stand under the statement, on its own page and where an article shows it. Their
    // formulas are the paper's: no symbol in them has to be declared.
    let fixture = Fixture::new("quote");
    fixture.write("results/Main theorem.md", &quoted(WORDS));
    let (vault, an) = fixture.analyze();
    assert!(an.diagnostics.is_empty(), "{:?}", an.diagnostics);
    for page in ["Main theorem", "Article"] {
        let html = &an.rendered[vault.resolve(page).unwrap()].html;
        assert!(
            html.contains("<details class=\"source-words\"><summary>In the words of Smith 2020, Theorem 1</summary><blockquote><p>Theorem 1. Under Gaussian inputs with <span class=\"katex\">"),
            "{page}: {html}"
        );
    }

    // Too few words to be found, too many to be a quote, two blocks, and a block out of place.
    let fixture = Fixture::new("quote-short");
    fixture.write("results/Main theorem.md", &quoted("The risk $R$ is small."));
    assert_eq!(fixture.codes(), vec!["bad-quote"]);
    let fixture = Fixture::new("quote-long");
    fixture.write("results/Main theorem.md", &quoted(&"many words of the paper ".repeat(60)));
    assert_eq!(fixture.codes(), vec!["bad-quote"]);
    // Words that pass for a formula because it never closes, and parts of a word or two.
    let fixture = Fixture::new("quote-open");
    fixture.write("results/Main theorem.md", &quoted(&WORDS.replace("$n > d$", "$n > d")));
    assert_eq!(fixture.codes(), vec!["bad-quote"]);
    let fixture = Fixture::new("quote-pieces");
    fixture.write("results/Main theorem.md", &quoted(&format!("{WORDS} [...] is never [...] large")));
    assert_eq!(fixture.codes(), vec!["bad-quote"]);
    let fixture = Fixture::new("quote-twice");
    fixture.write("results/Main theorem.md", &quoted(&format!("{WORDS}\n```\n\n```quote\n{WORDS}")));
    assert_eq!(fixture.codes(), vec!["bad-quote", "bad-quote"]);
    let fixture = Fixture::new("quote-late");
    fixture.write(
        "results/Main theorem.md",
        &format!(
            "{RESULT}With [[Gaussian inputs]], the [[risk]] is small.\n\n## Proof\n\nBy the [[key lemma]].\n\n```quote\n{WORDS}\n```\n"
        ),
    );
    assert_eq!(fixture.codes(), vec!["bad-quote"]);
    let fixture = Fixture::new("quote-article");
    fixture.write(
        "concepts/Article.md",
        &format!("{ARTICLE}Introduction.\n\n![[Main theorem]]\n\n```quote\n{WORDS}\n```\n"),
    );
    assert_eq!(fixture.codes(), vec!["bad-quote"]);
    // A statement that names no source has nobody's words to keep.
    let fixture = Fixture::new("quote-sourceless");
    fixture.write(
        "definitions/Risk.md",
        &format!("---\ntype: definition\nkind: quantity\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected loss.\n\n```quote\n{WORDS}\n```\n"),
    );
    assert_eq!(fixture.codes(), vec!["bad-quote"]);
}

#[test]
fn a_settled_conjecture_names_the_result_that_settled_it() {
    let conjecture = |status: &str| {
        format!(
            "---\ntype: conjecture\nsummary: A guess.\nstatus: {status}\nprovenance: published\nsource: \"[[smith2020result]]\"\nlocator: \"Conjecture 1\"\nabout: [\"[[Article]]\"]\nreview: draft\n---\nThe [[risk]] vanishes.\n"
        )
    };
    let with = |property: &str| RESULT.replace("review: draft\n", &format!("{property}: [\"[[A guess]]\"]\nreview: draft\n"));

    // Open: nothing has to settle it.
    let fixture = Fixture::new("conjecture-open");
    fixture.write("conjectures/A guess.md", &conjecture("open"));
    assert_eq!(fixture.codes(), Vec::<&str>::new());

    // Proved, and the wiki holds no result that implies it.
    let fixture = Fixture::new("conjecture-proved-by-nothing");
    fixture.write("conjectures/A guess.md", &conjecture("proved"));
    assert_eq!(fixture.codes(), vec!["settled-without-result"]);
    // Evidence for it does not prove it.
    fixture.write("results/Key lemma.md", &(with("supports") + "The [[risk]] is bounded.\n"));
    assert_eq!(fixture.codes(), vec!["settled-without-result"]);
    fixture.write("results/Key lemma.md", &(with("implies") + "The [[risk]] is bounded.\n"));
    assert_eq!(fixture.codes(), Vec::<&str>::new());

    // Refuted: by a result that contradicts it, whichever of the two says so.
    let fixture = Fixture::new("conjecture-refuted");
    fixture.write("conjectures/A guess.md", &conjecture("refuted"));
    assert_eq!(fixture.codes(), vec!["settled-without-result"]);
    fixture.write("results/Key lemma.md", &(with("contradicts") + "The [[risk]] is bounded.\n"));
    assert_eq!(fixture.codes(), Vec::<&str>::new());
    fixture.write("results/Key lemma.md", &(RESULT.to_string() + "The [[risk]] is bounded.\n"));
    fixture.write(
        "conjectures/A guess.md",
        &conjecture("refuted").replace("review: draft\n", "contradicts: [\"[[Key lemma]]\"]\nreview: draft\n"),
    );
    assert_eq!(fixture.codes(), Vec::<&str>::new());
}

#[test]
fn original_work_is_marked_supported_and_kept_apart() {
    let original = "---\ntype: result\nsummary: A new bound.\nrigor: proved\nprovenance: original\nauthor: A model 1.0\ndate: \"2026-12-08\"\nabout: [\"[[Article]]\"]\nreview: draft\n---\nThe [[risk]] is at most one.\n";

    // Complete: accepted, and listed on the article it is about.
    let fixture = Fixture::new("original-ok");
    fixture.write("results/New bound.md", &format!("{original}\n## Proof\n\nDirect.\n"));
    let (vault, an) = fixture.analyze();
    assert!(an.diagnostics.is_empty(), "{:?}", an.diagnostics);
    assert_eq!(relation(&vault, &an, "New bound", "about", "Article"), Some(false));

    // Without a proof it is not a proved result.
    let fixture = Fixture::new("original-unproved");
    fixture.write("results/New bound.md", original);
    assert_eq!(fixture.codes(), vec!["unsupported-original"]);

    // Without an author, a date and a place to be listed, nobody can weigh or find it.
    let fixture = Fixture::new("original-anonymous");
    fixture.write(
        "results/New bound.md",
        &(original
            .replace("author: A model 1.0\n", "")
            .replace("date: \"2026-12-08\"\n", "")
            .replace("about: [\"[[Article]]\"]\n", "")
            + "\n## Proof\n\nDirect.\n"),
    );
    let codes = fixture.codes();
    // Three provenance errors, and the note is an orphan because nothing lists it.
    assert_eq!(codes.iter().filter(|c| **c == "bad-provenance").count(), 3, "{codes:?}");

    // An author cannot mark it as checked against a source that does not exist.
    let fixture = Fixture::new("original-review");
    fixture.write(
        "results/New bound.md",
        &(original.replace("review: draft", "review: source-checked") + "\n## Proof\n\nDirect.\n"),
    );
    assert_eq!(fixture.codes(), vec!["bad-review"]);

    // Articles embed published statements only.
    let fixture = Fixture::new("original-embedded");
    fixture.write("results/New bound.md", &format!("{original}\n## Proof\n\nDirect.\n"));
    fixture.write("concepts/Article.md", &format!("{ARTICLE}![[Main theorem]]\n\n![[New bound]]\n"));
    assert_eq!(fixture.codes(), vec!["original-in-article"]);
}

#[test]
fn an_original_finding_is_rerun_or_is_a_conjecture() {
    let finding = "---\ntype: result\nsummary: A measured risk.\nrigor: empirical\nprovenance: original\nauthor: A model 1.0\ndate: \"2026-12-08\"\nabout: [\"[[Article]]\"]\nexperiment: least-squares-risk-limit\nreview: draft\n---\nThe [[risk]] is close to one.\n\n## Method\n\nAs the experiment says.\n";

    // With an experiment that the repository holds, and a method in words: accepted.
    let fixture = Fixture::new("finding-ok");
    fixture.write("results/Measured risk.md", finding);
    let (vault, an) = fixture.analyze();
    assert!(an.diagnostics.is_empty(), "{:?}", an.diagnostics);
    assert_eq!(
        vault.notes[index(&vault, "Measured risk")].experiment.as_deref(),
        Some("least-squares-risk-limit")
    );

    // Without one, nobody can run it again: it is not a result.
    let fixture = Fixture::new("finding-unrepeatable");
    fixture.write(
        "results/Measured risk.md",
        &finding.replace("experiment: least-squares-risk-limit\n", ""),
    );
    assert_eq!(fixture.codes(), vec!["unsupported-original"]);

    // The experiment must exist, and the message names those that do.
    let fixture = Fixture::new("finding-unknown");
    fixture.write(
        "results/Measured risk.md",
        &finding.replace("least-squares-risk-limit", "my-notebook"),
    );
    let (_, an) = fixture.analyze();
    assert_eq!(an.diagnostics.len(), 1, "{:?}", an.diagnostics);
    assert_eq!(an.diagnostics[0].code, "unknown-experiment");
    assert!(an.diagnostics[0].message.contains("least-squares-risk-limit"));

    // A published theorem may name an experiment that checks it; an article may not.
    let fixture = Fixture::new("finding-check");
    fixture.write(
        "results/Key lemma.md",
        &(RESULT
            .replace(
                "rigor: proved\n",
                "rigor: proved\nkind: lemma\nexperiment: least-squares-risk-limit\n",
            )
            .replace("Theorem 1", "Lemma 2")
            + "The [[risk]] is bounded.\n"),
    );
    assert!(fixture.codes().is_empty());
    fixture.write(
        "concepts/Article.md",
        &format!(
            "{}![[Main theorem]]\n",
            ARTICLE.replace("review: draft", "experiment: least-squares-risk-limit\nreview: draft")
        ),
    );
    assert_eq!(fixture.codes(), vec!["unknown-property"]);

    // What cannot be rerun is a conjecture, and says what speaks for it.
    let conjecture = "---\ntype: conjecture\nsummary: A guess.\nstatus: open\nprovenance: original\nauthor: A model 1.0\ndate: \"2026-12-08\"\nabout: [\"[[Article]]\"]\nreview: draft\n---\nThe [[risk]] is at most one for every width.\n";
    let fixture = Fixture::new("conjecture-bare");
    fixture.write("conjectures/A guess.md", conjecture);
    assert_eq!(fixture.codes(), vec!["unsupported-original"]);
    let fixture = Fixture::new("conjecture-supported");
    fixture.write(
        "conjectures/A guess.md",
        &format!("{conjecture}\n## Evidence\n\nIt holds for widths up to 100 in runs described here.\n"),
    );
    assert!(fixture.codes().is_empty(), "{:?}", fixture.codes());
}

#[test]
fn a_checked_page_names_who_checked_it() {
    // A draft has been checked by nobody.
    let fixture = Fixture::new("checked-draft");
    fixture.write(
        "definitions/Risk.md",
        "---\ntype: definition\nkind: quantity\nsummary: Expected loss.\nreview: draft\nchecked-by: Ada\n---\nThe **risk** is the expected loss.\n",
    );
    assert_eq!(fixture.codes(), vec!["bad-review"]);

    // A page that has been checked says by whom.
    let checked = "---\ntype: definition\nkind: quantity\nsummary: Expected loss.\nreview: source-checked\nchecked-by: Ada Lovelace\n---\nThe **risk** is the expected loss.\n";
    let fixture = Fixture::new("checked-anonymous");
    fixture.write("definitions/Risk.md", &checked.replace("checked-by: Ada Lovelace\n", ""));
    assert_eq!(fixture.codes(), vec!["bad-review"]);
    let fixture = Fixture::new("checked-named");
    fixture.write("definitions/Risk.md", checked);
    let (vault, an) = fixture.analyze();
    assert!(an.diagnostics.is_empty(), "{:?}", an.diagnostics);
    assert_eq!(vault.notes[index(&vault, "Risk")].checked_by.as_deref(), Some("Ada Lovelace"));

    // Original work is checked by somebody other than its author, however the name is typed.
    let original = "---\ntype: result\nsummary: A new bound.\nrigor: proved\nprovenance: original\nauthor: A model 1.0\ndate: \"2026-12-08\"\nabout: [\"[[Article]]\"]\nreview: independently-checked\nchecked-by: CHECKER\n---\nThe [[risk]] is at most one.\n\n## Proof\n\nDirect.\n";
    let fixture = Fixture::new("checked-by-author");
    fixture.write("results/New bound.md", &original.replace("CHECKER", " a model 1.0"));
    assert_eq!(fixture.codes(), vec!["bad-review"]);
    let fixture = Fixture::new("checked-by-another");
    fixture.write("results/New bound.md", &original.replace("CHECKER", "Another model 2.0"));
    assert!(fixture.codes().is_empty(), "{:?}", fixture.codes());
}

#[test]
fn dependencies_between_statements_must_not_loop() {
    let fixture = Fixture::new("cycle");
    fixture.write(
        "definitions/Risk.md",
        "---\ntype: definition\nkind: quantity\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected [[loss]].\n",
    );
    fixture.write(
        "definitions/Loss.md",
        "---\ntype: definition\nkind: quantity\nsummary: Pointwise error.\nreview: draft\n---\nThe **loss** is what the [[risk]] averages.\n",
    );
    let (_, an) = fixture.analyze();
    let errors: Vec<&str> = an
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| d.code)
        .collect();
    assert_eq!(errors, vec!["dependency-cycle"]);
}

/// The check of the authors' spellings compares a spelling with those of its family name only.
/// Compared with every other spelling, the 12,000 authors of this bibliography take minutes;
/// the wiki's own took a minute of every command once it had as many.
#[test]
fn a_large_bibliography_is_checked_in_step_with_its_size() {
    let fixture = Fixture::new("large-bibliography");
    for paper in 0..300 {
        let mut authors: Vec<String> = (0..40).map(|author| format!("Given{author} Family{paper}")).collect();
        // One author is written in two ways, in two of the papers.
        match paper {
            7 => authors.push("Wilhelmina Quine".to_string()),
            8 => authors.push("W. Quine".to_string()),
            _ => {}
        }
        fixture.write(
            &format!("papers/family{paper}.md"),
            &format!(
                "---\ntype: paper\ntitle: \"Paper number {paper}\"\nauthors: [{}]\nyear: 2020\nurl: https://example.org/{paper}\nsummary: A paper.\nreview: draft\n---\nText.\n",
                authors.join(", ")
            ),
        );
    }
    let started = std::time::Instant::now();
    let (_, an) = fixture.analyze();
    let took = started.elapsed();
    let variants: Vec<String> = an
        .diagnostics
        .iter()
        .filter(|d| d.code == "author-variant")
        .map(|d| d.to_string())
        .collect();
    assert_eq!(variants.len(), 1, "{variants:#?}");
    assert!(
        variants[0].starts_with("wiki/papers/family8.md") && variants[0].contains("\"W. Quine\" may be \"Wilhelmina Quine\""),
        "{variants:#?}"
    );
    assert!(took.as_secs() < 30, "the analysis of 300 papers by 12,000 authors took {took:?}");
}

#[test]
fn each_paper_has_one_note_and_each_author_one_spelling() {
    let fixture = Fixture::new("bibliography");
    // The same preprint under a second key, with the name of its author shortened.
    fixture.write(
        "papers/smith2021result.md",
        "---\ntype: paper\ntitle: \"A result, revisited\"\nauthors: [A. Smith, Bo Chen]\nyear: 2021\narxiv: \"2001.00001\"\nsummary: A paper.\nreview: draft\n---\nText.\n",
    );
    fixture.write(
        "concepts/Article.md",
        &format!("{ARTICLE}Introduction, with [[smith2021result]].\n\n![[Main theorem]]\n"),
    );
    let (vault, an) = fixture.analyze();
    let found: Vec<String> = an.diagnostics.iter().map(|d| d.to_string()).collect();
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found[0].contains("error[duplicate-paper]") && found[0].contains("same arXiv identifier"),
        "{found:#?}"
    );
    assert!(
        found[1].contains("warning[author-variant]") && found[1].contains("\"A. Smith\" may be \"Ann Smith\""),
        "{found:#?}"
    );
    assert!(found.iter().all(|d| d.starts_with("wiki/papers/smith2021result.md")), "{found:#?}");

    // The index of authors puts each under the family name, with the papers they wrote.
    let authors = dlt_core::bib::authors(&vault);
    let names: Vec<String> = authors.iter().map(|a| a.name.inverted()).collect();
    assert_eq!(names, ["Chen, Bo", "Smith, A.", "Smith, Ann"]);
    assert_eq!(authors[2].papers, vec![index(&vault, "smith2020result")]);
    // Newest first.
    let order: Vec<&str> = dlt_core::bib::papers(&vault)
        .iter()
        .map(|&i| vault.notes[i].name.as_str())
        .collect();
    assert_eq!(order, ["smith2021result", "smith2020result"]);
}

/// The fixture with a notation note, and with formulas in its statements: the definition
/// declares a symbol, and the lemma, the theorem and the article use it without declaring it.
fn with_notation(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    fixture.write("Home.md", "---\ntype: home\nsummary: Home.\n---\nSee [[Topic]] and [[Symbols]].\n");
    fixture.write(
        "notation/Symbols.md",
        "---\ntype: notation\nsummary: Symbols.\n---\n## Sizes\n\n- $n$ — the number of samples.\n- $R$ — the risk.\n\n## Spellings\n\n- `^T` → `^\\top` — the transpose.\n",
    );
    fixture.write(
        "definitions/Risk.md",
        "---\ntype: definition\nkind: quantity\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** $R$ of a predictor $h$ is its expected loss.\n\n> [!notation]\n> - $h$ — a predictor.\n",
    );
    fixture.write(
        "results/Key lemma.md",
        &(RESULT.replace("rigor: proved\n", "rigor: proved\nkind: lemma\n") + "The [[risk]] of $h$ is bounded.\n"),
    );
    fixture.write(
        "results/Main theorem.md",
        &format!("{RESULT}With [[Gaussian inputs]], the [[risk]] of $h$ is at most $c / n$.\n\n> [!notation]\n> - $c$ — a constant.\n\n## Proof\n\nBy the [[key lemma]].\n"),
    );
    fixture.write(
        "concepts/Article.md",
        &format!("{ARTICLE}The bound on $h$ falls as $n$ grows.\n\n![[Main theorem]]\n"),
    );
    fixture
}

#[test]
fn symbols_are_declared_once_and_inherited() {
    let fixture = with_notation("notation");
    let (vault, an) = fixture.analyze();
    let problems: Vec<String> = an.diagnostics.iter().map(|d| d.to_string()).collect();
    assert!(problems.is_empty(), "{problems:#?}");

    let entry = |note: &str, key: &str| an.notation.resolve(index(&vault, note), key).map(|e| &an.notation.entries[e]);
    // Wiki-wide.
    assert!(entry("Article", "n").unwrap().global);
    // Declared by the definition; reaches the lemma through its link, and the article through
    // the theorem it embeds.
    for note in ["Risk", "Key lemma", "Main theorem", "Article"] {
        let h = entry(note, "h").unwrap_or_else(|| panic!("h has no meaning in {note}"));
        assert_eq!(vault.notes[h.note].name, "Risk");
        assert_eq!(h.meaning, "a predictor.");
    }
    assert_eq!(vault.notes[entry("Article", "c").unwrap().note].name, "Main theorem");
    assert!(entry("Key lemma", "c").is_none());

    let h = an.notation.entries.iter().position(|e| e.key == "h").unwrap();
    let users: Vec<&str> = an.notation.used_by[h].iter().map(|&i| vault.notes[i].name.as_str()).collect();
    assert_eq!(users, ["Article", "Risk", "Key lemma", "Main theorem"]);

    // The theorem's own page lists its symbols; the article that embeds it does not.
    assert!(an.rendered[index(&vault, "Main theorem")].html.contains("a constant."));
    assert!(!an.rendered[index(&vault, "Article")].html.contains("a constant."));
}

#[test]
fn every_symbol_needs_a_meaning() {
    let fixture = with_notation("undeclared");
    fixture.write(
        "concepts/Article.md",
        &format!("{ARTICLE}With $q$ and $\\hat{{h}}$ and $h_n$.\n\n![[Main theorem]]\n"),
    );
    // The accented and the indexed letter have a meaning through `h`; `q` has none.
    let (_, an) = fixture.analyze();
    let found: Vec<String> = an.diagnostics.iter().map(|d| d.to_string()).collect();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("undeclared-symbol") && found[0].contains("`$q$`"), "{found:#?}");
}

#[test]
fn marks_on_a_symbol_need_no_declaration_of_their_own() {
    let fixture = with_notation("marks");
    fixture.write(
        "definitions/Risk.md",
        "---\ntype: definition\nkind: quantity\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** $R$ of a predictor $h$ is its expected loss, and $h^\\star$ is the predictor of least risk.\n\n> [!notation]\n> - $h$ — a predictor.\n> - $h^\\star$ — the predictor of least risk.\n",
    );
    fixture.write(
        "concepts/Article.md",
        &format!("{ARTICLE}Compare $R(h^\\star)$ with $R^\\star$, $\\hat R_n$ and $q^\\star$.\n\n![[Main theorem]]\n"),
    );
    // The star on `h` was declared with it, and the one on `R` marks an optimum of a declared
    // symbol. Neither gives a meaning to `q`.
    let (_, an) = fixture.analyze();
    let found: Vec<String> = an.diagnostics.iter().map(|d| d.to_string()).collect();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains("undeclared-symbol") && found[0].contains("`$q$`"), "{found:#?}");
    let starred = an
        .notation
        .entries
        .iter()
        .position(|e| e.key == r"h^{\star}")
        .expect("declared with its star");
    assert!(!an.notation.used_by[starred].is_empty());
}

#[test]
fn wiki_wide_symbols_cannot_be_redefined() {
    let fixture = with_notation("reserved");
    fixture.write(
        "assumptions/Gaussian inputs.md",
        "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nreview: draft\n---\nThe $n$ inputs are standard normal.\n\n> [!notation]\n> - $n$ — the dimension.\n",
    );
    assert_eq!(fixture.codes(), vec!["reserved-symbol"]);
}

#[test]
fn one_symbol_has_one_meaning_on_a_page() {
    let fixture = with_notation("clash");
    fixture.write(
        "assumptions/Gaussian inputs.md",
        "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nreview: draft\n---\nThe inputs are normal with bandwidth $h$.\n\n> [!notation]\n> - $h$ — the bandwidth.\n",
    );
    // The theorem builds on both declarations, and the article embeds the theorem.
    let (_, an) = fixture.analyze();
    let clashes: Vec<(&str, &str)> = an.diagnostics.iter().map(|d| (d.code, d.path.as_str())).collect();
    assert_eq!(
        clashes,
        vec![
            ("notation-clash", "wiki/concepts/Article.md"),
            ("notation-clash", "wiki/results/Main theorem.md")
        ]
    );
}

#[test]
fn a_clash_matters_only_where_the_text_uses_the_symbol() {
    let fixture = with_notation("clash-unused");
    fixture.write(
        "assumptions/Gaussian inputs.md",
        "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nreview: draft\n---\nThe inputs are normal with bandwidth $h$.\n\n> [!notation]\n> - $h$ — the bandwidth.\n",
    );
    // The article embeds the theorem and does not write $h$ itself; the theorem declares which
    // $h$ it means. Each embedded statement is shown with the meanings of its own reach.
    fixture.write(
        "concepts/Article.md",
        &format!("{ARTICLE}The bound falls as $n$ grows.\n\n![[Main theorem]]\n"),
    );
    fixture.write(
        "results/Main theorem.md",
        &format!("{RESULT}With [[Gaussian inputs]], the [[risk]] of $h$ is at most $c / n$.\n\n> [!notation]\n> - $c$ — a constant.\n> - $h$ — the predictor whose risk is bounded.\n\n## Proof\n\nBy the [[key lemma]].\n"),
    );
    let (vault, an) = fixture.analyze();
    let found: Vec<String> = an.diagnostics.iter().map(|d| d.to_string()).collect();
    assert!(found.is_empty(), "{found:#?}");
    let h = an
        .notation
        .resolve(index(&vault, "Main theorem"), "h")
        .map(|e| &an.notation.entries[e])
        .unwrap();
    assert_eq!(vault.notes[h.note].name, "Main theorem");
}

#[test]
fn spellings_and_entries_are_checked() {
    let fixture = with_notation("spelling");
    fixture.write(
        "concepts/Article.md",
        &format!("{ARTICLE}Then $n^T$ and $n^\\top$.\n\n![[Main theorem]]\n"),
    );
    // The transpose is misspelt, and read as written it is a power of an undeclared `T`.
    assert_eq!(fixture.codes(), vec!["unwanted-spelling", "undeclared-symbol"]);

    let fixture = with_notation("entry");
    fixture.write(
        "results/Main theorem.md",
        &format!("{RESULT}With [[Gaussian inputs]], the [[risk]] of $h$ is small.\n\n> [!notation]\n> - $c$ - a constant.\n> A remark.\n\n## Proof\n\nBy the [[key lemma]].\n"),
    );
    // The malformed entry declares nothing, so its symbol is undeclared as well.
    assert_eq!(
        fixture.codes(),
        vec!["bad-notation-entry", "undeclared-symbol", "bad-notation-entry"]
    );
}

#[test]
fn a_figure_is_named_captioned_and_part_of_the_page() {
    let fixture = Fixture::new("figures");
    let figure = dlt_figures::all()[0].id;
    let article = |block: &str| format!("{ARTICLE}Introduction.\n\n![[Main theorem]]\n\n```widget\n{block}\n```\n");

    // The caption is Markdown like the rest of the page: its links and citations count.
    fixture.write(
        "concepts/Article.md",
        &article(&format!(
            "id: {figure}\ncaption: The [[risk]] in a simulation, after [[smith2020result]]."
        )),
    );
    let (vault, an) = fixture.analyze();
    let found: Vec<String> = an.diagnostics.iter().map(|d| d.to_string()).collect();
    assert!(found.is_empty(), "{found:#?}");
    let page = index(&vault, "Article");
    let html = &an.rendered[page].html;
    assert!(
        html.contains(&format!(
            "<figure class=\"widget\" data-widget=\"{figure}\"><a class=\"widget-thumb\" href=\"../../figures/{figure}/\""
        )),
        "{html}"
    );
    // The page holds a small picture and the caption; the figure itself is on its own page.
    assert!(
        html.contains("<svg class=\"fig fig-thumb\"") && html.contains("<figcaption>The <a "),
        "{html}"
    );
    assert!(!html.contains("data-hover") && !html.contains("fig-controls"), "{html}");
    let uses = &an.rendered[page].figures;
    assert_eq!(uses.len(), 1);
    assert!(uses[0].id == figure && uses[0].note == page && uses[0].caption.starts_with("The [["));
    assert!(an.links[page].contains(&index(&vault, "Risk")));
    assert!(an.cites[page].contains(&index(&vault, "smith2020result")));

    // What is wrong with a block is reported, and a link in a caption is checked like any other.
    for (block, code) in [
        ("id: no-such-figure\ncaption: Nothing.".to_string(), "unknown-widget"),
        (format!("id: {figure}"), "bad-widget"),
        (format!("id: {figure}\ncaption:"), "bad-widget"),
        (format!("id: {figure}\ncaption: Text.\nheight: 3"), "bad-widget"),
        ("caption: Text.".to_string(), "bad-widget"),
        (format!("id: {figure}\ncaption: See [[Nowhere]]."), "unknown-link"),
    ] {
        fixture.write("concepts/Article.md", &article(&block));
        assert_eq!(fixture.codes(), [code], "{block}");
    }
}

#[test]
fn a_figure_block_defines_a_figure_that_is_the_picture_of_its_note() {
    let fixture = Fixture::new("formula-figures");
    let plain = ARTICLE.replace("image: double-descent-least-squares\n", "");
    let block = "```figure\nid: risk-against-noise\ntitle: The risk against the noise *σ*\nabout: The risk of the main theorem, one plus the slope times the square of the noise, over noise levels from zero to two and slopes from zero to two.\nx: noise *σ* | 0 .. 2\ny: risk | 0 .. 5\ncontrol: a | slope *a* | 0 .. 2 step 0.1 | 1\nseries: risk | 1 + a * x^2\n```\n";
    let theorem =
        |block: &str| format!("{RESULT}With [[Gaussian inputs]], the [[risk]] is small.\n\n{block}\n## Proof\n\nBy the [[key lemma]].\n");
    // The statement defines the figure, and the article that embeds the statement takes it as
    // its picture. The block shows nothing where it stands.
    fixture.write("results/Main theorem.md", &theorem(block));
    fixture.write(
        "concepts/Article.md",
        &format!("{plain}Introduction.\n\n![[Main theorem]]\n\nDiscussion.\n"),
    );
    let (vault, an) = fixture.analyze();
    let found: Vec<String> = an.diagnostics.iter().map(|d| d.to_string()).collect();
    assert!(found.is_empty(), "{found:#?}");
    let picture = |caption: Option<&str>| {
        Some(Picture {
            figure: "risk-against-noise".to_string(),
            caption: caption.map(str::to_string),
        })
    };
    let theorem_page = index(&vault, "Main theorem");
    assert_eq!(vault.notes[theorem_page].figures, ["risk-against-noise"]);
    assert_eq!(an.pictures[theorem_page], picture(None));
    assert_eq!(an.pictures[index(&vault, "Article")], picture(None));
    let html = &an.rendered[theorem_page].html;
    assert!(!html.contains("risk-against-noise") && !html.contains("series:"), "{html}");
    let figure = dlt_figures::find("risk-against-noise").expect("the block defines the figure");
    assert_eq!(figure.file, "wiki/results/Main theorem.md");
    assert!(dlt_figures::all().iter().any(|f| f.id == "risk-against-noise"));

    // Another note shows it with a `widget` block, as any figure.
    fixture.write(
        "concepts/Article.md",
        &format!("{plain}Introduction.\n\n```widget\nid: risk-against-noise\ncaption: The [[risk]].\n```\n\n![[Main theorem]]\n"),
    );
    let (vault, an) = fixture.analyze();
    let found: Vec<String> = an.diagnostics.iter().map(|d| d.to_string()).collect();
    assert!(found.is_empty(), "{found:#?}");
    assert_eq!(an.pictures[index(&vault, "Article")], picture(Some("The [[risk]].")));

    // What is wrong with a block is reported at its line: the series is the 19th line of the
    // note, and its formula names nothing the figure knows. A widget block that names the
    // figure that failed is reported too.
    fixture.write("results/Main theorem.md", &theorem(&block.replace("1 + a * x^2", "1 + b")));
    let (_, an) = fixture.analyze();
    let wrong: Vec<_> = an.diagnostics.iter().filter(|d| d.code == "bad-figure").collect();
    assert_eq!(wrong.len(), 1, "{:#?}", an.diagnostics);
    assert_eq!(wrong[0].line, Some(19));
    assert!(wrong[0].message.contains("`b` is not a name"), "{}", wrong[0].message);
    assert!(an.diagnostics.iter().any(|d| d.code == "unknown-widget"));

    // Two notes may not define one figure.
    fixture.write("results/Main theorem.md", &theorem(block));
    fixture.write(
        "results/Key lemma.md",
        &(RESULT.replace("Theorem 1", "Lemma 2") + "The [[risk]] is bounded.\n\n" + block),
    );
    assert!(fixture.codes().contains(&"bad-figure"));
}

#[test]
fn the_first_figure_of_a_page_is_its_picture() {
    let fixture = Fixture::new("pictures");
    let (figure, other) = (dlt_figures::all()[0].id, dlt_figures::all()[1].id);
    let plain = ARTICLE.replace("image: double-descent-least-squares\n", "");
    let two = format!(
        "Introduction.\n\n![[Main theorem]]\n\n```widget\nid: {figure}\ncaption: The [[risk]] in a simulation.\n```\n\nMore.\n\n```widget\nid: {other}\ncaption: Another.\n```\n"
    );

    // An article that names no picture: its first figure is the picture, which the page shows
    // at its top. The text has a card for the second figure only.
    fixture.write("concepts/Article.md", &format!("{plain}{two}"));
    let (vault, an) = fixture.analyze();
    let found: Vec<String> = an.diagnostics.iter().map(|d| d.to_string()).collect();
    assert!(found.is_empty(), "{found:#?}");
    let page = index(&vault, "Article");
    let html = &an.rendered[page].html;
    assert_eq!(html.matches("<figure class=\"widget\"").count(), 1, "{html}");
    assert!(html.contains(&format!("data-widget=\"{other}\"")), "{html}");
    let uses = &an.rendered[page].figures;
    assert!(uses.len() == 2 && uses[0].lead && !uses[1].lead);
    let picture = |figure: &str, caption: Option<&str>| {
        Some(Picture {
            figure: figure.to_string(),
            caption: caption.map(str::to_string),
        })
    };
    assert_eq!(an.pictures[page], picture(figure, Some("The [[risk]] in a simulation.")));
    // A statement shows no figure. It takes the one whose caption links to it, and has none
    // when no caption does. A paper and a hub have no picture unless the hub names one.
    assert_eq!(an.pictures[index(&vault, "Risk")], picture(figure, None));
    assert_eq!(an.pictures[index(&vault, "Main theorem")], None);
    assert_eq!(an.pictures[index(&vault, "smith2020result")], None);
    assert_eq!(an.pictures[index(&vault, "Topic")], None);

    // A note that names its picture keeps every figure in its text.
    fixture.write(
        "concepts/Article.md",
        &format!("{}{two}", ARTICLE.replace("double-descent-least-squares", other)),
    );
    let (vault, an) = fixture.analyze();
    let page = index(&vault, "Article");
    assert_eq!(an.rendered[page].html.matches("<figure class=\"widget\"").count(), 2);
    assert_eq!(an.pictures[page], picture(other, None));

    // An article without a picture is told so, unless it is a stub. A picture is a figure
    // that exists, and only pages with a picture may name one.
    fixture.write("concepts/Article.md", &format!("{plain}Introduction.\n\n![[Main theorem]]\n"));
    assert_eq!(fixture.codes(), vec!["no-picture"]);
    fixture.write(
        "concepts/Article.md",
        &format!(
            "{}Introduction.\n\n![[Main theorem]]\n",
            plain.replace("review: draft", "review: stub")
        ),
    );
    assert!(fixture.codes().is_empty());
    fixture.write(
        "concepts/Article.md",
        &format!(
            "{}Introduction.\n\n![[Main theorem]]\n",
            ARTICLE.replace("double-descent-least-squares", "no-such-figure")
        ),
    );
    assert_eq!(fixture.codes(), vec!["unknown-image"]);
    fixture.write("concepts/Article.md", &format!("{ARTICLE}Introduction.\n\n![[Main theorem]]\n"));
    fixture.write(
        "papers/smith2020result.md",
        &fs::read_to_string(fixture.dir.join("papers/smith2020result.md"))
            .unwrap()
            .replace("review: draft", "review: draft\nimage: double-descent-least-squares"),
    );
    assert_eq!(fixture.codes(), vec!["unknown-property"]);
}

#[test]
fn two_notes_cannot_share_a_web_address_through_their_other_names() {
    let fixture = Fixture::new("addresses");
    let risk = |aliases: &str| {
        format!(
            "---\ntype: definition\nkind: quantity\naliases: [{aliases}]\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected loss.\n"
        )
    };
    // Other names are fine as long as each leads to one note.
    fixture.write("definitions/Risk.md", &risk("Expected loss, Population risk"));
    assert!(fixture.codes().is_empty());
    let (vault, _) = fixture.analyze();
    let note = &vault.notes[index(&vault, "Risk")];
    assert_eq!(vault.old_slugs(note), ["expected-loss", "population-risk"]);
    // "Main-theorem" is not the name of the theorem, but it would have the theorem's address.
    fixture.write("definitions/Risk.md", &risk("Main-theorem"));
    assert_eq!(fixture.codes(), vec!["slug-collision"]);
}

#[test]
fn the_hubs_say_what_type_a_page_has() {
    let fixture = Fixture::new("types");
    fixture.write(
        "Home.md",
        "---\ntype: home\nsummary: Home.\n---\nSee [[Topic]] and [[Catalogue]].\n",
    );
    let hub = |properties: &str, list: &str| format!("---\ntype: hub\nsummary: A catalogue.\nsymbol: '\\kappa'\n{properties}---\n{list}");
    // A second hub has a symbol of its own.
    let second = |properties: &str, list: &str| hub(properties, list).replace("\\kappa", "\\sigma");
    // A page about which no hub says anything is a concept, as the article of the fixture is.
    fixture.write("hubs/Catalogue.md", &hub("", "- [[Planned thing]] — a page to come.\n"));
    let (_, an) = fixture.analyze();
    assert!(an.diagnostics.is_empty(), "{:?}", an.diagnostics);
    assert_eq!(an.wanted["planned thing"].kind, NoteType::Concept);
    // A hub says what all the pages on its list are, and an entry says it for itself.
    fixture.write(
        "hubs/Catalogue.md",
        &hub(
            "lists: phenomenon\n",
            "- [[Planned thing]] — a page to come.\n- [[Other thing]] (model) — another.\n",
        ),
    );
    let (_, an) = fixture.analyze();
    assert!(an.diagnostics.is_empty(), "{:?}", an.diagnostics);
    assert_eq!(an.wanted["planned thing"].kind, NoteType::Phenomenon);
    assert_eq!(an.wanted["other thing"].kind, NoteType::Model);
    // A note is of the type that the hubs give it.
    fixture.write("hubs/Catalogue.md", &hub("lists: phenomenon\n", "- [[Article]] — the article.\n"));
    assert_eq!(fixture.codes(), vec!["type-differs-from-plan"]);
    fixture.write(
        "hubs/Catalogue.md",
        &hub("lists: phenomenon\n", "- [[Article]] (concept) — the article.\n"),
    );
    assert!(fixture.codes().is_empty());
    // And a note that is no concept is listed as what it is.
    fixture.write("hubs/Catalogue.md", &hub("", "- [[Planned thing]] — a page to come.\n"));
    fixture.write(
        "concepts/Article.md",
        &format!(
            "{}Introduction.\n\n![[Main theorem]]\n",
            ARTICLE.replace("type: concept", "type: framework")
        ),
    );
    assert!(fixture.codes().contains(&"type-differs-from-plan"));
    fixture.write("concepts/Article.md", &format!("{ARTICLE}Introduction.\n\n![[Main theorem]]\n"));
    // Two hubs cannot give one page two types.
    fixture.write(
        "hubs/Catalogue.md",
        &hub("lists: phenomenon\n", "- [[Planned thing]] — a page to come.\n"),
    );
    fixture.write(
        "hubs/Second.md",
        &second("lists: model\n", "- [[Planned thing]] — a page to come.\n"),
    );
    assert!(fixture.codes().contains(&"planned-as-two-types"));
    fixture.write(
        "hubs/Second.md",
        &second("lists: model\n", "- [[Planned thing]] (phenomenon) — a page to come.\n"),
    );
    assert!(!fixture.codes().contains(&"planned-as-two-types"));
    // Only an article has a type that a hub can give.
    fixture.write(
        "hubs/Second.md",
        &second("lists: result\n", "- [[Planned thing]] — a page to come.\n"),
    );
    assert!(fixture.codes().contains(&"bad-lists"));
    fixture.write("hubs/Second.md", &second("", "- [[Planned thing]] (result) — a page to come.\n"));
    assert!(fixture.codes().contains(&"bad-planned-type"));
    // A page cannot be planned under a name that a paper has: its title leads to the paper.
    fixture.write("hubs/Second.md", &second("lists: model\n", "- [[A result]] — a model to come.\n"));
    assert!(fixture.codes().contains(&"planned-name-taken"), "{:?}", fixture.codes());
    fixture.write(
        "hubs/Second.md",
        &second("lists: model\n", "- [[A model of the result]] — a model to come.\n"),
    );
    assert!(!fixture.codes().contains(&"planned-name-taken"));
}

#[test]
fn an_article_has_the_sections_of_its_template() {
    let fixture = Fixture::new("sections");
    fixture.write(
        "meta/templates/concept.md",
        "---\ntype: concept\nsummary:\nreview: draft\n---\n\nLead paragraph: what **{{title}}** is, and why it matters.\n\n## Intuition\n\n<!-- Say it without a formula.\nOn two lines. -->\n\n## Formal statement\n",
    );
    let article = |body: &str| fixture.write("concepts/Article.md", &format!("{ARTICLE}{body}"));
    let (vault, _) = fixture.analyze();
    assert_eq!(vault.outline(NoteType::Concept), ["Intuition", "Formal statement"]);
    assert!(vault.outline(NoteType::Model).is_empty());
    // The article of the fixture has neither section.
    assert_eq!(fixture.codes(), vec!["missing-section", "missing-section"]);
    // With both, and one more between them, it is in order.
    let good = "Introduction.\n\n## Intuition\n\nAn idea.\n\n## An aside\n\nWords.\n\n## Formal statement\n\n![[Main theorem]]\n";
    article(good);
    assert!(fixture.codes().is_empty());
    // The sections come in the order of the template.
    article("Introduction.\n\n## Formal statement\n\n![[Main theorem]]\n\n## Intuition\n\nAn idea.\n");
    assert_eq!(fixture.codes(), vec!["section-order"]);
    // A section holds something, and a comment is not something.
    article("Introduction.\n\n## Intuition\n\n<!-- to do -->\n\n## Formal statement\n\n![[Main theorem]]\n");
    assert_eq!(fixture.codes(), vec!["empty-section"]);
    // What the template says to the author does not stay in the page.
    article(&good.replace("Introduction.", "Lead paragraph: what **Article** is, and why it matters."));
    assert_eq!(fixture.codes(), vec!["template-text"]);
    article(&good.replace("An idea.", "<!-- Say it without a formula.\nOn two lines. -->\nAn idea."));
    assert_eq!(fixture.codes(), vec!["template-text"]);
    // A stub is an outline: it may lack sections, and its sections may be empty.
    fixture.write(
        "concepts/Article.md",
        &format!(
            "{}Introduction.\n\n![[Main theorem]]\n\n## Intuition\n",
            ARTICLE.replace("review: draft", "review: stub")
        ),
    );
    assert!(fixture.codes().is_empty());
}

#[test]
fn a_hub_has_a_symbol_of_its_own() {
    let fixture = Fixture::new("hub-symbols");
    let (vault, an) = fixture.analyze();
    assert_eq!(vault.notes[index(&vault, "Topic")].symbol.as_deref(), Some("\\tau"));
    assert!(an.diagnostics.is_empty(), "{:?}", an.diagnostics);

    // A hub without a symbol is told so, and the vault is still valid.
    fixture.write("hubs/Other.md", "---\ntype: hub\nsummary: Another hub.\n---\nSee [[Topic]].\n");
    fixture.write("Home.md", "---\ntype: home\nsummary: Home.\n---\nSee [[Topic]] and [[Other]].\n");
    let (_, an) = fixture.analyze();
    let found: Vec<_> = an.diagnostics.iter().map(|d| (d.code, d.severity)).collect();
    assert_eq!(found, [("no-symbol", Severity::Warning)]);

    // Two hubs cannot have one symbol, since it is what tells them apart.
    let other = |symbol: &str| format!("---\ntype: hub\nsummary: Another hub.\nsymbol: '{symbol}'\n---\nSee [[Topic]].\n");
    fixture.write("hubs/Other.md", &other("\\tau"));
    assert_eq!(fixture.codes(), ["symbol-twice"]);

    // A symbol is a formula that can be set, and a short one.
    fixture.write("hubs/Other.md", &other("\\notacommand{"));
    assert_eq!(fixture.codes(), ["bad-symbol"]);
    fixture.write("hubs/Other.md", &other(&"x+".repeat(20)));
    assert_eq!(fixture.codes(), ["bad-symbol"]);
    fixture.write("hubs/Other.md", &other("\\mathbb{R}^d"));
    assert!(fixture.codes().is_empty());

    // Only a hub has one.
    fixture.write(
        "definitions/Risk.md",
        "---\ntype: definition\nkind: quantity\nsummary: Expected loss.\nsymbol: 'R'\nreview: draft\n---\nThe **risk** is the expected loss.\n",
    );
    assert_eq!(fixture.codes(), ["unknown-property"]);
}

#[test]
fn the_sidebar_names_notes_and_pages_of_the_site() {
    let fixture = Fixture::new("sidebar");
    let section = |items: Vec<NavItem>| {
        vec![NavSection {
            title: "Section".to_string(),
            items,
        }]
    };
    let page = |key: &str| NavItem::Page { page: key.to_string() };
    let (vault, an) = fixture.analyze_with(section(vec![NavItem::Note("Topic".to_string()), page("recent")]));
    assert!(an.diagnostics.is_empty(), "{:?}", an.diagnostics);
    let (title, items) = &an.nav[0];
    assert_eq!(title, "Section");
    assert!(matches!(items[0], NavEntry::Note(i) if i == index(&vault, "Topic")));
    assert!(matches!(items[1], NavEntry::Page(page) if page.path == "recent/" && page.title == "Recent changes"));

    // What names neither a note nor a page of the site is an error in the configuration.
    let (_, an) = fixture.analyze_with(section(vec![NavItem::Note("Nothing".to_string()), page("nothing")]));
    let found: Vec<_> = an.diagnostics.iter().map(|d| (d.code, d.path.as_str())).collect();
    assert_eq!(found, [("unknown-nav-item", "site.yaml"), ("unknown-nav-item", "site.yaml")]);
}

#[test]
fn a_condition_says_which_part_of_the_setup_it_restricts() {
    use dlt_core::model::Axis;
    use dlt_core::setting;

    const ASSUMPTION: &str = "---\ntype: assumption\nsummary: A condition.\nreview: draft\n---\n";
    let assumption = |axis: &str, text: &str| ASSUMPTION.replace("review:", &format!("{axis}review:")) + text + "\n";

    // An assumption names the part of the setup that it restricts.
    let fixture = Fixture::new("axes");
    // A note that nothing links to yet is reported too, and is not what is tested here.
    let found = |an: &Analysis| -> Vec<&'static str> { an.diagnostics.iter().map(|d| d.code).filter(|code| *code != "orphan").collect() };
    let codes = || found(&fixture.analyze().1);
    fixture.write("assumptions/Small steps.md", &assumption("", "The learning rate is small."));
    assert_eq!(codes(), ["no-axis"]);
    // The vault is not valid with it: no statement could say on which part it holds under it.
    let is_error = |code: &str| {
        let (_, an) = fixture.analyze();
        an.diagnostics.iter().any(|d| d.code == code && d.severity == Severity::Error)
    };
    assert!(is_error("no-axis"));
    fixture.write(
        "assumptions/Small steps.md",
        &assumption("axis: optimizer\n", "The learning rate is small."),
    );
    assert_eq!(codes(), ["bad-value"]);
    fixture.write(
        "assumptions/Small steps.md",
        &assumption("axis: algorithm\n", "The learning rate is small."),
    );
    assert!(codes().is_empty());
    let (vault, _) = fixture.analyze();
    assert_eq!(vault.notes[index(&vault, "Small steps")].axes, [Axis::Algorithm]);
    assert_eq!(vault.notes[index(&vault, "Gaussian inputs")].axes, [Axis::Data]);

    // One that is joint by nature names two parts, and one that names more is several conditions.
    fixture.write(
        "assumptions/Separable data.md",
        &assumption("axis: [data, target]\n", "Some weight vector classifies every example correctly."),
    );
    assert!(codes().is_empty());
    fixture.write(
        "assumptions/Separable data.md",
        &assumption(
            "axis: [data, target, objective]\n",
            "Some weight vector classifies every example correctly.",
        ),
    );
    assert_eq!(codes(), ["bundled-assumption"]);
    assert!(is_error("bundled-assumption"));
    fixture.write(
        "assumptions/Separable data.md",
        &assumption("axis: [data, data]\n", "Some weight vector classifies every example correctly."),
    );
    assert_eq!(codes(), ["bad-value"]);
    fixture.write(
        "assumptions/Separable data.md",
        &assumption("axis: [data, target]\n", "Some weight vector classifies every example correctly."),
    );

    // A note that only lists conditions is a named set of them and restricts nothing itself.
    // What holds under it holds under each of them.
    fixture.write(
        "assumptions/Standing setup.md",
        &assumption("", "The source assumes [[small steps]] and [[Gaussian inputs]] throughout."),
    );
    fixture.write(
        "results/Key lemma.md",
        &(RESULT
            .replace("rigor: proved\n", "rigor: proved\nkind: lemma\n")
            .replace("Theorem 1", "Lemma 2")
            + "Under the [[standing setup]], the [[risk]] is bounded.\n"),
    );
    let (vault, an) = fixture.analyze();
    assert!(found(&an).is_empty(), "{:?}", an.diagnostics);
    let (lemma, standing) = (index(&vault, "Key lemma"), index(&vault, "Standing setup"));
    assert!(setting::is_named_setting(&vault, &an.relations, standing));
    let held = setting::held(&an.relations, lemma);
    let names: Vec<(&str, Option<&str>)> = held
        .iter()
        .map(|h| {
            (
                vault.notes[h.note].name.as_str(),
                h.through.map(|via| vault.notes[via].name.as_str()),
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            ("Standing setup", None),
            ("Gaussian inputs", Some("Standing setup")),
            ("Small steps", Some("Standing setup"))
        ]
    );
    let on_data: Vec<usize> = setting::on_axis(&vault, &held, Axis::Data).iter().map(|h| h.note).collect();
    assert_eq!(on_data, [index(&vault, "Gaussian inputs")]);
    assert!(setting::on_axis(&vault, &held, Axis::Target).is_empty());

    // A definition says what it defines. One that defines a part of a setup has an axis, and
    // a result can hold under it; a result is only phrased in terms of any other.
    const DEFINITION: &str = "---\ntype: definition\nsummary: A term.\nreview: draft\n---\n";
    let definition = |properties: &str, text: &str| DEFINITION.replace("review:", &format!("{properties}review:")) + text + "\n";
    fixture.write(
        "definitions/Linear network.md",
        &definition("", "A **linear network** has no activation."),
    );
    assert_eq!(codes(), ["no-kind"]);
    assert!(is_error("no-kind"));
    fixture.write(
        "definitions/Linear network.md",
        &definition("kind: thing\n", "A **linear network** has no activation."),
    );
    assert_eq!(codes(), ["bad-value"]);
    fixture.write(
        "definitions/Linear network.md",
        &definition("kind: object\n", "A **linear network** has no activation."),
    );
    assert!(codes().is_empty());
    let theorem = |properties: &str| {
        RESULT.replace("review:", &format!("{properties}review:"))
            + "With [[Gaussian inputs]], the [[risk]] is small.\n\n## Proof\n\nBy the [[key lemma]].\n"
    };
    fixture.write("results/Main theorem.md", &theorem("assumes: [\"[[Linear network]]\"]\n"));
    let (_, an) = fixture.analyze();
    assert_eq!(found(&an), ["wrong-link-type"], "{:?}", an.diagnostics);
    let wrong = an.diagnostics.iter().find(|d| d.code == "wrong-link-type").unwrap();
    assert!(wrong.message.contains("has no `axis`"), "{}", wrong.message);
    fixture.write(
        "definitions/Linear network.md",
        &definition("kind: object\naxis: architecture\n", "A **linear network** has no activation."),
    );
    let (vault, an) = fixture.analyze();
    assert!(found(&an).is_empty(), "{:?}", an.diagnostics);
    assert_eq!(relation(&vault, &an, "Main theorem", "assumes", "Linear network"), Some(false));
    let held = setting::held(&an.relations, index(&vault, "Main theorem"));
    assert_eq!(setting::on_axis(&vault, &held, Axis::Architecture).len(), 1);
    // A link to such a definition in the text is still a use of it: the statement may name it
    // for another reason than to hold for it.
    assert_eq!(relation(&vault, &an, "Main theorem", "uses", "Risk"), Some(true));
    // A quantity is measured in a setup and is no part of one.
    fixture.write(
        "definitions/Risk.md",
        "---\ntype: definition\nkind: quantity\naxis: objective\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected loss.\n",
    );
    assert_eq!(codes(), ["bad-property"]);
    fixture.write(
        "definitions/Risk.md",
        "---\ntype: definition\nkind: quantity\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected loss.\n",
    );

    // A result says on which parts of the setup it does not depend. It cannot also hold under
    // a condition on such a part, and an observation shows no such thing.
    fixture.write(
        "results/Main theorem.md",
        &theorem("assumes: [\"[[Linear network]]\"]\nindependent-of: [initialization, regime]\n"),
    );
    let (vault, an) = fixture.analyze();
    assert!(found(&an).is_empty(), "{:?}", an.diagnostics);
    assert_eq!(
        vault.notes[index(&vault, "Main theorem")].independent_of,
        [Axis::Initialization, Axis::Regime]
    );
    fixture.write(
        "results/Main theorem.md",
        &theorem("assumes: [\"[[Linear network]]\"]\nindependent-of: [data]\n"),
    );
    let (_, an) = fixture.analyze();
    assert_eq!(found(&an), ["axis-contradiction"], "{:?}", an.diagnostics);
    let contradiction = an.diagnostics.iter().find(|d| d.code == "axis-contradiction").unwrap();
    assert!(contradiction.message.contains("[[Gaussian inputs]]"), "{}", contradiction.message);
    fixture.write("results/Main theorem.md", &theorem("independent-of: [trajectory]\n"));
    assert_eq!(codes(), ["bad-value"]);
    fixture.write("results/Main theorem.md", &theorem("unreported: [initialization]\n"));
    assert_eq!(codes(), ["bad-property"]);
    let finding = |properties: &str| {
        theorem(properties)
            .replace("rigor: proved", "rigor: empirical")
            .replace("## Proof", "## Method")
    };
    fixture.write("results/Main theorem.md", &finding("unreported: [initialization]\n"));
    assert!(codes().is_empty());
    fixture.write("results/Main theorem.md", &finding("independent-of: [initialization]\n"));
    assert_eq!(codes(), ["bad-property"]);
    fixture.write("results/Main theorem.md", &theorem(""));

    // Between two conditions, `implies` orders the conditions on one part of the setup: the
    // stronger one names the weaker one.
    fixture.write(
        "assumptions/Sub-Gaussian inputs.md",
        &assumption("axis: data\n", "The inputs have sub-Gaussian tails."),
    );
    fixture.write(
        "assumptions/Gaussian inputs.md",
        "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nimplies: [\"[[Sub-Gaussian inputs]]\"]\nreview: draft\n---\nThe inputs are standard normal.\n",
    );
    let (vault, an) = fixture.analyze();
    assert!(found(&an).is_empty(), "{:?}", an.diagnostics);
    assert_eq!(
        relation(&vault, &an, "Gaussian inputs", "implies", "Sub-Gaussian inputs"),
        Some(false)
    );
    // Not across two parts of the setup, not in a circle, and not written a second time the
    // other way round.
    fixture.write(
        "assumptions/Gaussian inputs.md",
        "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nimplies: [\"[[Small steps]]\"]\nreview: draft\n---\nThe inputs are standard normal.\n",
    );
    assert_eq!(codes(), ["implies-across-axes"]);
    fixture.write(
        "assumptions/Gaussian inputs.md",
        "---\ntype: assumption\naxis: data\nsummary: Inputs are Gaussian.\nimplies: [\"[[Sub-Gaussian inputs]]\"]\nreview: draft\n---\nThe inputs are standard normal.\n",
    );
    fixture.write(
        "assumptions/Sub-Gaussian inputs.md",
        &assumption(
            "axis: data\nimplies: [\"[[Gaussian inputs]]\"]\n",
            "The inputs have sub-Gaussian tails.",
        ),
    );
    assert_eq!(codes(), ["equivalent-conditions"]);
    fixture.write(
        "assumptions/Sub-Gaussian inputs.md",
        &assumption(
            "axis: data\ngeneralizes: [\"[[Gaussian inputs]]\"]\n",
            "The inputs have sub-Gaussian tails.",
        ),
    );
    assert_eq!(codes(), ["order-as-implies"]);
    // A definition that is no part of a setup claims nothing, and nothing follows from it.
    fixture.write(
        "assumptions/Sub-Gaussian inputs.md",
        &assumption("axis: data\nimplies: [\"[[Risk]]\"]\n", "The inputs have sub-Gaussian tails."),
    );
    assert_eq!(codes(), ["wrong-link-type"]);
}

#[test]
fn two_statements_are_compared_part_by_part() {
    use dlt_core::model::Axis;
    use dlt_core::setting::{self, Compared, Stand};

    let condition = |axis: &str, more: &str, text: &str| {
        format!("---\ntype: assumption\naxis: {axis}\nsummary: A condition.\n{more}review: draft\n---\n{text}\n")
    };
    let result = |properties: &str, text: &str| RESULT.replace("review:", &format!("{properties}review:")) + text + "\n";
    let fixture = Fixture::new("compare");
    fixture.write(
        "hubs/Architectures.md",
        "---\ntype: hub\nsummary: Networks.\nsymbol: '\\alpha'\nlists: architecture\n---\n- [[Residual network]] — a network.\n",
    );
    fixture.write(
        "assumptions/Gaussian inputs.md",
        &condition("data", "implies: [\"[[Isotropic inputs]]\"]\n", "The inputs are standard normal."),
    );
    fixture.write(
        "assumptions/Isotropic inputs.md",
        &condition("data", "", "The covariance of the inputs is the identity."),
    );
    fixture.write(
        "assumptions/Balanced classes.md",
        &condition("data", "", "Every class has the same number of examples."),
    );
    for dataset in ["First dataset", "Second dataset"] {
        fixture.write(
            &format!("assumptions/{dataset}.md"),
            &condition("data", "implies: [\"[[Balanced classes]]\"]\n", "The data is this dataset."),
        );
    }
    fixture.write("assumptions/Skewed dataset.md", &condition("data", "", "The data is this dataset."));
    fixture.write(
        "assumptions/Small steps.md",
        &condition("algorithm", "", "The learning rate is small."),
    );
    fixture.write(
        "assumptions/Wide layers.md",
        &condition("regime", "", "The width tends to infinity."),
    );
    fixture.write(
        "results/Main theorem.md",
        &result(
            "assumes: [\"[[Small steps]]\"]\nindependent-of: [initialization]\n",
            "With [[Gaussian inputs]], the [[risk]] is small.\n\n## Proof\n\nBy the [[key lemma]].",
        ),
    );
    fixture.write(
        "results/Wider theorem.md",
        &result(
            "assumes: [\"[[Isotropic inputs]]\"]\nindependent-of: [algorithm, initialization, regime]\n",
            "The [[risk]] is small.",
        ),
    );
    fixture.write(
        "results/Balanced theorem.md",
        &result(
            "assumes: [\"[[Balanced classes]]\", \"[[Wide layers]]\"]\n",
            "The [[risk]] is small.",
        ),
    );
    let observation = |conditions: &str| {
        result(
            &format!("assumes: [{conditions}]\narchitectures: [\"[[Residual network]]\"]\nunreported: [initialization]\n"),
            "The [[risk]] is small.",
        )
        .replace("rigor: proved", "rigor: empirical")
    };
    fixture.write(
        "results/Observation.md",
        &observation("\"[[First dataset]]\", \"[[Second dataset]]\""),
    );
    fixture.write("results/Smaller observation.md", &observation("\"[[First dataset]]\""));
    let (vault, an) = fixture.analyze();
    let problems: Vec<_> = an.diagnostics.iter().filter(|d| d.code != "orphan").collect();
    assert!(problems.is_empty(), "{problems:?}");
    let of = |name: &str| setting::setting(&vault, &an.relations, index(&vault, name));
    let names = |stand: &Stand| match stand {
        Stand::Under(held) => held.iter().map(|h| vault.notes[h.note].name.clone()).collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };

    // A theorem holds under its conditions, each on its part; whatever is chosen on the parts
    // it lists; and the note says nothing about the rest.
    let main = of("Main theorem");
    assert_eq!(names(main.stand(Axis::Data)), ["Gaussian inputs"]);
    assert_eq!(names(main.stand(Axis::Algorithm)), ["Small steps"]);
    assert_eq!(*main.stand(Axis::Initialization), Stand::Any);
    assert_eq!(main.unrecorded(), [Axis::Target, Axis::Architecture, Axis::Objective, Axis::Regime]);
    assert!(main.together && !main.is_empty());
    // An observation names the setups that were tried, and is run at the sizes it is run at.
    let observed = of("Observation");
    assert_eq!(names(observed.stand(Axis::Data)), ["First dataset", "Second dataset"]);
    assert_eq!(*observed.stand(Axis::Architecture), Stand::Under(Vec::new()));
    assert_eq!(observed.architectures, ["Residual network"]);
    assert_eq!(*observed.stand(Axis::Initialization), Stand::Unreported);
    assert_eq!(*observed.stand(Axis::Regime), Stand::AsRun);
    assert!(!observed.together);

    // A condition that implies another is the narrower of the two, and a statement that does
    // not depend on a part covers every statement on it.
    let compare = |axis, first: &str, second: &str| setting::compare(&an.relations, axis, &of(first), &of(second));
    assert_eq!(compare(Axis::Data, "Main theorem", "Wider theorem"), Compared::FirstWithin);
    assert_eq!(compare(Axis::Data, "Wider theorem", "Main theorem"), Compared::SecondWithin);
    assert_eq!(compare(Axis::Data, "Main theorem", "Main theorem"), Compared::Same);
    assert_eq!(compare(Axis::Algorithm, "Main theorem", "Wider theorem"), Compared::FirstWithin);
    assert_eq!(compare(Axis::Initialization, "Main theorem", "Wider theorem"), Compared::Same);
    assert_eq!(compare(Axis::Target, "Main theorem", "Wider theorem"), Compared::Unknown);
    assert_eq!(compare(Axis::Data, "Main theorem", "Balanced theorem"), Compared::Differ);
    // A theorem covers an observation on a part when every setup that was tried meets its
    // conditions there. A limit covers no run, and a source that does not report says nothing.
    assert_eq!(compare(Axis::Data, "Observation", "Balanced theorem"), Compared::FirstWithin);
    assert_eq!(compare(Axis::Regime, "Observation", "Balanced theorem"), Compared::Differ);
    assert_eq!(compare(Axis::Regime, "Observation", "Wider theorem"), Compared::FirstWithin);
    assert_eq!(compare(Axis::Initialization, "Observation", "Wider theorem"), Compared::Unknown);
    assert_eq!(compare(Axis::Architecture, "Observation", "Balanced theorem"), Compared::Unknown);
    assert_eq!(compare(Axis::Data, "Smaller observation", "Observation"), Compared::FirstWithin);
    assert_eq!(compare(Axis::Architecture, "Smaller observation", "Observation"), Compared::Same);
    fixture.write(
        "results/Observation.md",
        &observation("\"[[First dataset]]\", \"[[Skewed dataset]]\""),
    );
    let (vault, an) = fixture.analyze();
    let of = |name: &str| setting::setting(&vault, &an.relations, index(&vault, name));
    assert_eq!(
        setting::compare(&an.relations, Axis::Data, &of("Observation"), &of("Balanced theorem")),
        Compared::Differ
    );
}

#[test]
fn a_statement_says_what_it_shows_excludes_and_measures() {
    let fixture = Fixture::new("claims");
    let codes = || -> Vec<&'static str> {
        let (_, an) = fixture.analyze();
        an.diagnostics
            .iter()
            .filter(|d| d.severity == dlt_core::model::Severity::Error)
            .map(|d| d.code)
            .collect()
    };
    let theorem = |properties: &str| {
        RESULT.replace("review:", &format!("{properties}review:"))
            + "With [[Gaussian inputs]], the [[risk]] is small.\n\n## Proof\n\nBy the [[key lemma]].\n"
    };
    fixture.write(
        "definitions/Monotone risk.md",
        "---\ntype: definition\nkind: property\nsummary: The risk never rises.\nreview: draft\n---\nThe risk is **monotone** if it never rises with the sample size.\n",
    );
    // The theorem determines a quantity and says that a property holds.
    fixture.write(
        "results/Main theorem.md",
        &theorem("quantity: [\"[[Risk]]\"]\nshows: [\"[[Monotone risk]]\"]\n"),
    );
    let (vault, an) = fixture.analyze();
    assert!(codes().is_empty(), "{:?}", an.diagnostics);
    let related = |key: &str, to: &str| {
        let (from, to) = (index(&vault, "Main theorem"), index(&vault, to));
        an.relations
            .iter()
            .any(|r| r.from == from && r.to == to && r.prop == dlt_core::model::link_prop(key))
    };
    assert!(related("quantity", "Risk") && related("shows", "Monotone risk"));
    // What it shows is a phenomenon or a property, and what it measures a quantity.
    fixture.write("results/Main theorem.md", &theorem("shows: [\"[[Risk]]\"]\n"));
    let (_, an) = fixture.analyze();
    assert_eq!(codes(), ["wrong-link-type"], "{:?}", an.diagnostics);
    let wrong = an.diagnostics.iter().find(|d| d.code == "wrong-link-type").unwrap();
    assert!(
        wrong.message.contains("`kind: property`") && wrong.message.contains("has `kind: quantity`"),
        "{}",
        wrong.message
    );
    fixture.write("results/Main theorem.md", &theorem("quantity: [\"[[Monotone risk]]\"]\n"));
    assert_eq!(codes(), ["wrong-link-type"]);
    fixture.write("results/Main theorem.md", &theorem("excludes: [\"[[Gaussian inputs]]\"]\n"));
    assert_eq!(codes(), ["wrong-link-type"]);
    // A statement says that a thing occurs or that it does not, and not both.
    fixture.write(
        "results/Main theorem.md",
        &theorem("shows: [\"[[Monotone risk]]\"]\nexcludes: [\"[[Monotone risk]]\"]\n"),
    );
    assert_eq!(codes(), ["shows-and-excludes"]);
}

#[test]
fn a_reading_path_puts_each_page_after_what_it_rests_on() {
    let fixture = Fixture::new("reading-path");
    // Article rests on Middle and Basics, Middle on Basics and Ground; the order in which a
    // page names its prerequisites is kept where nothing else decides it.
    let with = |names: &[&str]| {
        let list: Vec<String> = names.iter().map(|n| format!("\"[[{n}]]\"")).collect();
        ARTICLE.replace(
            "status: partial\n",
            &format!("status: partial\nprerequisites: [{}]\n", list.join(", ")),
        )
    };
    fixture.write(
        "concepts/Article.md",
        &format!("{}Introduction.\n\n![[Main theorem]]\n", with(&["Middle", "Basics"])),
    );
    fixture.write("concepts/Middle.md", &format!("{}Text.\n", with(&["Basics", "Ground"])));
    fixture.write("concepts/Basics.md", &format!("{}Text.\n", with(&["Ground"])));
    fixture.write("concepts/Ground.md", &format!("{ARTICLE}Text.\n"));
    fixture.write(
        "hubs/Topic.md",
        "---\ntype: hub\nsummary: A hub.\nsymbol: '\\tau'\n---\n- [[Article]] — an article.\n- [[Middle]] — m.\n- [[Basics]] — b.\n- [[Ground]] — g.\n",
    );
    let (vault, _) = fixture.analyze();
    let names = |path: Vec<usize>| path.into_iter().map(|i| vault.notes[i].name.clone()).collect::<Vec<_>>();
    assert_eq!(
        names(reading_path(&vault, index(&vault, "Article"))),
        ["Ground", "Basics", "Middle"]
    );
    assert_eq!(names(reading_path(&vault, index(&vault, "Middle"))), ["Ground", "Basics"]);
    assert!(reading_path(&vault, index(&vault, "Ground")).is_empty());
    // A cycle, which the checks report, does not make the path go round.
    fixture.write("concepts/Ground.md", &format!("{}Text.\n", with(&["Article"])));
    let (vault, _) = fixture.analyze();
    assert_eq!(
        names(reading_path(&vault, index(&vault, "Article"))),
        ["Ground", "Basics", "Middle"]
    );
}

#[test]
fn a_comment_is_dropped_whatever_the_line_ends() {
    // With the line ends of Windows the parser gives the end of the line of a comment on its own.
    for ends in ["\n", "\r\n"] {
        let fixture = Fixture::new(&format!("comment-{}", ends.len()));
        let text = format!("{ARTICLE}Introduction.\n\n<!-- one line -->\n\nMore.\n\n<!-- two\nlines -->\n\nDiscussion.\n");
        fixture.write("concepts/Article.md", &text.replace('\n', ends));
        let (_, analysis) = fixture.analyze();
        let found: Vec<_> = analysis.diagnostics.iter().filter(|found| found.code == "raw-html").collect();
        assert!(found.is_empty(), "{found:?}");
    }
}
