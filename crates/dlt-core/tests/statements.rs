//! Statement notes end to end: a small vault on disk, loaded and analysed.

use std::fs;
use std::path::PathBuf;

use dlt_core::analyze::{Analysis, analyze};
use dlt_core::config::Config;
use dlt_core::model::{LINK_PROPS, Severity};
use dlt_core::vault::Vault;

/// A vault in a temporary folder, removed when the test ends.
struct Fixture {
    dir: PathBuf,
}

const ARTICLE: &str = "---\ntype: concept\nsummary: An article.\nhome: \"[[Topic]]\"\nstatus: partial\nreview: draft\n---\n";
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
            "---\ntype: hub\nsummary: A hub.\n---\n- [[Article]] — an article.\n",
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
            "---\ntype: definition\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected loss.\n",
        );
        fixture.write(
            "assumptions/Gaussian inputs.md",
            "---\ntype: assumption\nsummary: Inputs are Gaussian.\nreview: draft\n---\nThe inputs are standard normal.\n",
        );
        fixture
    }

    fn write(&self, rel: &str, content: &str) {
        let path = self.dir.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn analyze(&self) -> (Vault, Analysis) {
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
        "---\ntype: definition\nsummary: Expected loss.\nreview: draft\n---\nThe risk.\n\n![[Gaussian inputs]]\n",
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
fn dependencies_between_statements_must_not_loop() {
    let fixture = Fixture::new("cycle");
    fixture.write(
        "definitions/Risk.md",
        "---\ntype: definition\nsummary: Expected loss.\nreview: draft\n---\nThe **risk** is the expected [[loss]].\n",
    );
    fixture.write(
        "definitions/Loss.md",
        "---\ntype: definition\nsummary: Pointwise error.\nreview: draft\n---\nThe **loss** is what the [[risk]] averages.\n",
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
