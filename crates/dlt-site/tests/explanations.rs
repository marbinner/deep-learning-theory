//! The explanations of a phenomenon against the evidence, and the tasks that the notes leave open.

use std::fs;
use std::path::PathBuf;

use dlt_core::analyze::{Analysis, analyze};
use dlt_core::config::Config;
use dlt_core::vault::Vault;
use dlt_site::explanations::{self, Standing};
use dlt_site::known;
use dlt_site::next::{self, Kind};

struct Wiki(PathBuf);

impl Wiki {
    fn new(name: &str) -> Wiki {
        let root = std::env::temp_dir().join(format!("dlt-explanations-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let wiki = Wiki(root);
        wiki.write("site.yaml", "title: Test\nvault: wiki\nbase_url: https://example.org/\n");
        wiki.write(
            "wiki/phenomena/Delay.md",
            "---\ntype: phenomenon\nsummary: It comes late.\nstatus: open\nreview: draft\n---\n> [!claim]\n> It comes late.\n",
        );
        wiki.write(
            "wiki/models/Toy.md",
            "---\ntype: model\nsummary: A toy.\nreview: draft\n---\nA toy.\n",
        );
        wiki
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn conjecture(&self, name: &str, more: &str) {
        self.write(
            &format!("wiki/conjectures/{name}.md"),
            &format!("---\ntype: conjecture\nsummary: {name} says why.\nstatus: open\nprovenance: published\n{more}review: draft\n---\nIt is so.\n"),
        );
    }

    fn result(&self, name: &str, more: &str) {
        self.write(
            &format!("wiki/results/{name}.md"),
            &format!(
                "---\ntype: result\nsummary: {name}.\nrigor: empirical\nprovenance: published\n{more}review: draft\n---\nIt was seen.\n"
            ),
        );
    }

    fn load(&self) -> (Vault, Analysis) {
        let cfg = Config::load(&self.0.join("site.yaml")).unwrap();
        let vault = Vault::load(&cfg.vault_dir(), &cfg.vault).unwrap();
        let an = analyze(&cfg, &vault);
        (vault, an)
    }
}

impl Drop for Wiki {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn delay(vault: &Vault) -> usize {
    vault.resolve("Delay").unwrap()
}

#[test]
fn an_explanation_stands_by_the_results_that_name_it() {
    let wiki = Wiki::new("standing");
    let explains = "explains: [\"[[Delay]]\"]\n";
    // The relation `contradicts` counts whichever of the two notes says it.
    wiki.conjecture("Norm", &format!("{explains}contradicts: [\"[[No decay]]\"]\n"));
    wiki.conjecture("Circuit", explains);
    wiki.conjecture("Phase", explains);
    wiki.conjecture("Elsewhere", "");
    wiki.result("Clamp", "supports: [\"[[Norm]]\", \"[[Circuit]]\"]\nabout: [\"[[Delay]]\"]\n");
    wiki.result("No decay", "shows: [\"[[Delay]]\"]\n");
    wiki.result("Seen again", "shows: [\"[[Delay]]\"]\n");
    let (vault, an) = wiki.load();
    let topics = known::topics(&vault, &an);
    let account = explanations::account(&vault, &an, &topics, delay(&vault));
    let standing: Vec<(&str, Standing)> = account
        .explanations
        .iter()
        .map(|e| (vault.notes[e.note].name.as_str(), e.standing))
        .collect();
    assert_eq!(
        standing,
        [
            ("Circuit", Standing::Supported),
            ("Norm", Standing::Contested),
            ("Phase", Standing::Untested)
        ]
    );
    // What bears on none of them is listed, and what bears on one is not.
    let silent: Vec<&str> = account.silent.iter().map(|&n| vault.notes[n].name.as_str()).collect();
    assert_eq!(silent, ["Seen again"]);
    let text = account.text(&vault);
    assert!(
        text.contains("contradicted by: No decay (empirical)") && text.contains("Phase [no source] untested"),
        "{text}"
    );
    assert!(
        account
            .markdown(&vault)
            .contains("| [[Norm]] | contested | [[Clamp]] | [[No decay]] |")
    );
    // The tasks: the explanation with evidence on both sides, then the one with none.
    let tasks = next::tasks(&vault, &an, &topics);
    let first: Vec<(Kind, &str)> = tasks.iter().map(|t| (t.kind, vault.notes[t.notes[0]].name.as_str())).collect();
    assert_eq!(first, [(Kind::Contested, "Norm"), (Kind::Untested, "Phase")]);
}

#[test]
fn results_that_say_opposite_things_are_a_task_until_a_relation_connects_them() {
    let wiki = Wiki::new("opposed");
    let toy = "models: [\"[[Toy]]\"]\n";
    wiki.result("It occurs", &format!("shows: [\"[[Delay]]\"]\n{toy}"));
    wiki.result("It does not", &format!("excludes: [\"[[Delay]]\"]\n{toy}"));
    // In no setting that both name: nothing to compare.
    wiki.result("Not elsewhere", "excludes: [\"[[Delay]]\"]\n");
    let opposed = |wiki: &Wiki| {
        let (vault, an) = wiki.load();
        let topics = known::topics(&vault, &an);
        let tasks = next::about(next::tasks(&vault, &an, &topics), delay(&vault));
        tasks.iter().filter(|t| t.kind == Kind::Opposed).count()
    };
    assert_eq!(opposed(&wiki), 1);
    wiki.result(
        "It does not",
        &format!("excludes: [\"[[Delay]]\"]\ncontradicts: [\"[[It occurs]]\"]\n{toy}"),
    );
    assert_eq!(opposed(&wiki), 0);
}

#[test]
fn a_phenomenon_without_an_explanation_and_unchecked_original_work_are_tasks() {
    let wiki = Wiki::new("missing");
    wiki.result("Seen", "shows: [\"[[Delay]]\"]\n");
    let ours = |review: &str| {
        format!(
            "---\ntype: result\nsummary: Ours.\nrigor: proved\nprovenance: original\nauthor: A model 1.0\ndate: \"2026-12-13\"\nsupports: [\"[[Seen]]\"]\nabout: [\"[[Delay]]\"]\nreview: {review}\n---\nIt holds.\n\n## Proof\n\nBy inspection.\n"
        )
    };
    let kinds = |wiki: &Wiki| -> Vec<Kind> {
        let (vault, an) = wiki.load();
        next::tasks(&vault, &an, &known::topics(&vault, &an))
            .iter()
            .map(|t| t.kind)
            .collect()
    };
    wiki.write("wiki/results/Ours.md", &ours("draft"));
    assert_eq!(kinds(&wiki), [Kind::Unexplained, Kind::Unchecked]);
    wiki.write("wiki/results/Ours.md", &ours("independently-checked\nchecked-by: Somebody"));
    assert_eq!(kinds(&wiki), [Kind::Unexplained]);
}

#[test]
fn the_page_of_a_phenomenon_has_a_row_for_each_explanation() {
    let wiki = Wiki::new("page");
    wiki.conjecture("Slow decay", "explains: [\"[[Delay]]\"]\nmodels: [\"[[Toy]]\"]\n");
    wiki.conjecture("Late features", "explains: [\"[[Delay]]\"]\nmodels: [\"[[Toy]]\"]\n");
    wiki.result(
        "Held weights still generalize",
        "shows: [\"[[Delay]]\"]\nmodels: [\"[[Toy]]\"]\ncontradicts: [\"[[Slow decay]]\"]\n",
    );
    let cfg = Config::load(&wiki.0.join("site.yaml")).unwrap();
    let (vault, an) = wiki.load();
    let out = wiki.0.join("site");
    dlt_site::site::build(&cfg, &vault, &an, &out, None).unwrap();
    let page = fs::read_to_string(out.join("wiki/delay/index.html")).unwrap();
    assert!(page.contains("Explanations and the evidence"));
    let section = &page[page.find("id=\"evidence\"").unwrap()..];
    let slow = section.find("Slow decay").unwrap();
    let late = section.find("Late features").unwrap();
    assert!(late < slow, "the explanations stand by title");
    assert!(section.contains("Held weights still generalize"));
    let toy = fs::read_to_string(out.join("wiki/toy/index.html")).unwrap();
    assert!(!toy.contains("Explanations and the evidence"));
}
