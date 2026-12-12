//! Entries of the catalogue end to end: definitions with a `family`, in a small vault on disk.
//! The entries here are made up for the tests and cite a made-up paper.

use std::fs;
use std::path::PathBuf;

use dlt_core::analyze::{Analysis, analyze};
use dlt_core::catalogue::{Datum, compare, compare_text};
use dlt_core::config::Config;
use dlt_core::model::{LINK_PROPS, NoteType, Severity, family};
use dlt_core::vault::Vault;

struct Fixture {
    dir: PathBuf,
}

/// The front matter of an entry of a family, before its own properties.
fn entry(family: &str, kind: &str, axis: Option<&str>) -> String {
    let axis = axis.map(|axis| format!("axis: {axis}\n")).unwrap_or_default();
    format!(
        "---\ntype: definition\nkind: {kind}\nfamily: {family}\nsummary: An entry.\n{axis}source: \"[[smith2020result]]\"\nlocator: \"Section 2\"\nreview: draft\n"
    )
}

impl Fixture {
    /// Two activation functions, one a variant of the other, a normalization, a trained model
    /// built from them, and a result that holds for the model.
    fn new(name: &str) -> Fixture {
        let dir = std::env::temp_dir().join(format!("dlt-catalogue-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let fixture = Fixture { dir };
        fixture.write("Home.md", "---\ntype: home\nsummary: Home.\n---\nSee [[Topic]].\n");
        fixture.write(
            "hubs/Topic.md",
            "---\ntype: hub\nsummary: A hub.\nsymbol: '\\tau'\n---\n- [[Swish]] (activation) — a planned activation.\n- [[Planned article]] — a planned concept.\n",
        );
        fixture.write(
            "papers/smith2020result.md",
            "---\ntype: paper\ntitle: \"A result\"\nauthors: [Ann Smith]\nyear: 2020\narxiv: \"2001.00001\"\nsummary: A paper.\nreview: draft\n---\nText.\n",
        );
        fixture.write(
            "definitions/Ramp.md",
            &(entry("activation", "object", Some("architecture"))
                + "formula: \"\\\\max(0, z)\"\nsmooth: no\nmonotone: yes\npositively-homogeneous: true\n---\nThe **ramp** keeps a positive input and sets a negative one to zero.\n\n```quote\nThe ramp keeps a positive input and sets every negative input to zero.\n```\n"),
        );
        fixture.write(
            "definitions/Soft ramp.md",
            &(entry("activation", "object", Some("architecture"))
                + "variant-of: \"[[Ramp]]\"\nsmooth: yes\nmonotone: yes\n---\nThe **soft ramp** smooths the [[ramp]].\n"),
        );
        fixture.write(
            "definitions/Scale norm.md",
            &(entry("normalization", "object", Some("architecture"))
                + "normalizes-over: features\ncentres: no\n---\nThe **scale norm** divides by the root mean square.\n"),
        );
        fixture.write(
            "definitions/Model A.md",
            &(entry("trained-model", "object", None)
                + "# Release\nreleased: 2024-12\nopen-weights: yes\nconfig: https://example.org/config.json\n# Size\nparameters: 6.71e11\nlayers: 61\nactivation: \"[[Soft ramp]]\"\nnormalization: [\"[[Scale norm]]\"]\nnorm-placement: pre\n---\nThe **model A** is a trained model.\n"),
        );
        fixture.write(
            "definitions/Model B.md",
            &(entry("trained-model", "object", None)
                + "parameters: \"2.35e11\"\nlayers: 61\nactivation: \"[[Ramp]]\"\nopen-weights: no\n---\nThe **model B** is a trained model.\n"),
        );
        fixture.write(
            "results/Model A is fast.md",
            "---\ntype: result\nsummary: A result.\nrigor: empirical\nprovenance: published\nsource: \"[[smith2020result]]\"\nlocator: \"Table 1\"\nreview: draft\n---\n[[Model A]] trains fast.\n",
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
            home_title: None,
            base_url: String::new(),
            repo_url: String::new(),
            branch: "main".to_string(),
            vault: "wiki".to_string(),
            nav: Vec::new(),
            doi: None,
            indexnow: None,
            root: self.dir.clone(),
            file: "site.yaml".to_string(),
        };
        let vault = Vault::load(&self.dir, "wiki").unwrap();
        let an = analyze(&cfg, &vault);
        (vault, an)
    }

    fn errors(&self) -> Vec<(String, &'static str, String)> {
        self.analyze()
            .1
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .map(|d| (d.path.clone(), d.code, d.message.clone()))
            .collect()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn has(errors: &[(String, &'static str, String)], file: &str, code: &str, words: &str) -> bool {
    errors
        .iter()
        .any(|(path, found, message)| path.ends_with(file) && *found == code && message.contains(words))
}

#[test]
fn a_good_entry_is_read_with_the_values_of_its_family() {
    let fixture = Fixture::new("good");
    let (vault, an) = fixture.analyze();
    let errors: Vec<_> = an.diagnostics.iter().filter(|d| d.severity == Severity::Error).collect();
    assert!(errors.is_empty(), "{errors:#?}");
    let model = &vault.notes[vault.resolve("Model A").unwrap()];
    assert_eq!(model.kind, NoteType::Definition);
    assert_eq!(model.family.unwrap().key, "trained-model");
    assert!(matches!(model.value("parameters"), Some(Datum::Amount(x)) if *x == 6.71e11));
    assert!(matches!(model.value("layers"), Some(Datum::Count(61))));
    assert!(matches!(model.value("open-weights"), Some(Datum::YesNo(true))));
    assert!(matches!(model.value("released"), Some(Datum::Month(m)) if m == "2024-12"));
    assert!(matches!(model.value("norm-placement"), Some(Datum::Choices(keys)) if keys == &["pre"]));
    assert!(model.value("vocabulary").is_none());
    let b = &vault.notes[vault.resolve("Model B").unwrap()];
    assert!(matches!(b.value("parameters"), Some(Datum::Amount(x)) if *x == 2.35e11));
    let ramp = &vault.notes[vault.resolve("Ramp").unwrap()];
    assert!(matches!(ramp.value("formula"), Some(Datum::Formula(tex)) if tex == "\\max(0, z)"));
    assert!(matches!(ramp.value("smooth"), Some(Datum::YesNo(false))));

    // What a property of the family names is what the entry is built from; `variant-of` is
    // declared.
    let rel = |from: &str, key: &str, to: &str| {
        let (from, to) = (vault.resolve(from).unwrap(), vault.resolve(to).unwrap());
        an.relations
            .iter()
            .find(|r| r.from == from && r.to == to && LINK_PROPS[r.prop].key == key)
            .map(|r| r.derived)
    };
    assert_eq!(rel("Model A", "built-from", "Soft ramp"), Some(true));
    assert_eq!(rel("Model A", "built-from", "Scale norm"), Some(true));
    assert_eq!(rel("Soft ramp", "variant-of", "Ramp"), Some(false));
    // The result that names the model depends on it, as on any definition.
    assert_eq!(rel("Model A is fast", "uses", "Model A"), Some(true));

    // A planned entry has its family.
    let swish = an.wanted.values().find(|w| w.name == "Swish").unwrap();
    assert_eq!((swish.kind, swish.family), (NoteType::Definition, Some("activation")));
}

#[test]
fn the_linter_reports_what_does_not_fit_the_family() {
    let fixture = Fixture::new("bad");
    fixture.write(
        "definitions/Odd.md",
        &(entry("activations", "object", Some("architecture")) + "smooth: yes\n---\nThe **odd** one.\n"),
    );
    fixture.write(
        "definitions/Typo.md",
        &(entry("activation", "object", Some("architecture")) + "smoth: yes\n---\nThe **typo** one.\n"),
    );
    fixture.write(
        "definitions/Wrong form.md",
        &(entry("trained-model", "object", None)
            + "layers: many\nparameters: -3\nreleased: December\nmodalities: [text, smell]\nopen-weights: maybe\nconfig: example.org\n---\nThe **wrong form**.\n"),
    );
    fixture.write(
        "definitions/Crossed.md",
        &(entry("normalization", "object", Some("architecture")) + "variant-of: \"[[Ramp]]\"\n---\nThe **crossed** one.\n"),
    );
    fixture.write(
        "definitions/Misbuilt.md",
        &(entry("trained-model", "object", None)
            + "activation: \"[[Scale norm]]\"\nnormalization: \"[[Swish]]\"\ntoken-mixer: \"[[Planned article]]\"\n---\nThe **misbuilt** one.\n"),
    );
    fixture.write(
        "definitions/Plain.md",
        "---\ntype: definition\nkind: object\nsummary: No family.\nreview: draft\nsmooth: yes\nvariant-of: \"[[Ramp]]\"\n---\nThe **plain** one.\n",
    );
    fixture.write(
        "definitions/Axisless.md",
        "---\ntype: definition\nkind: object\nfamily: activation\nsummary: No axis.\nreview: draft\n---\nThe **axisless** one.\n",
    );
    fixture.write(
        "definitions/Swish.md",
        &(entry("normalization", "object", Some("architecture")) + "---\nThe **swish**, planned as an activation.\n"),
    );
    let errors = fixture.errors();
    assert!(has(&errors, "Odd.md", "unknown-family", "activation, normalization"), "{errors:#?}");
    // The properties of a family whose name is misspelt are not reported as well.
    assert!(!has(&errors, "Odd.md", "unknown-property", "smooth"));
    assert!(has(&errors, "Typo.md", "unknown-property", "formula, smooth, monotone"));
    for (key, form) in [
        ("layers", "a whole number"),
        ("parameters", "a number, 0 or more"),
        ("released", "a month"),
        ("modalities", "one or more of: text, image"),
        ("open-weights", "yes or no"),
        ("config", "a web address"),
    ] {
        assert!(
            has(&errors, "Wrong form.md", "bad-value", &format!("`{key}` takes {form}")),
            "{key}: {errors:#?}"
        );
    }
    assert!(has(&errors, "Crossed.md", "wrong-link-type", "entries of the family normalization"));
    assert!(has(
        &errors,
        "Misbuilt.md",
        "wrong-link-type",
        "[[Scale norm]] is an entry of the family normalization"
    ));
    assert!(has(
        &errors,
        "Misbuilt.md",
        "wrong-link-type",
        "[[Planned article]] is planned as a concept"
    ));
    assert!(has(
        &errors,
        "Plain.md",
        "unknown-property",
        "give the definition its `family` first"
    ));
    assert!(has(&errors, "Axisless.md", "no-axis", "architecture"));
    assert!(has(&errors, "Axisless.md", "no-source", "source"));
    assert!(has(&errors, "Swish.md", "type-differs-from-plan", "family activation"));
    // A slot that takes one link takes no list.
    let fixture = Fixture::new("single");
    fixture.write(
        "definitions/Two activations.md",
        &(entry("trained-model", "object", None) + "activation: [\"[[Ramp]]\", \"[[Soft ramp]]\"]\n---\nThe **two**.\n"),
    );
    assert!(has(&fixture.errors(), "Two activations.md", "bad-value", "a single link"));
}

#[test]
fn variants_do_not_go_round_in_a_circle() {
    let fixture = Fixture::new("cycle");
    fixture.write(
        "definitions/Ramp.md",
        &(entry("activation", "object", Some("architecture")) + "variant-of: \"[[Soft ramp]]\"\n---\nThe **ramp**.\n"),
    );
    assert!(has(&fixture.errors(), "", "variant-cycle", "Ramp"));
}

#[test]
fn entries_of_a_family_are_compared_property_by_property() {
    let fixture = Fixture::new("compare");
    let (vault, _) = fixture.analyze();
    let models = [vault.resolve("Model A").unwrap(), vault.resolve("Model B").unwrap()];
    let trained = family("trained-model").unwrap();
    let rows = compare(&vault, trained, &models);
    let row = |key: &str| rows.iter().find(|row| row.prop.key == key).unwrap();
    assert!(row("parameters").differ);
    assert_eq!(row("parameters").values, vec![Some("671 B".to_string()), Some("235 B".to_string())]);
    assert!(!row("layers").differ);
    assert!(row("activation").differ);
    assert!(row("open-weights").differ);
    // What one entry does not give is not known, and differs from nothing.
    assert!(!row("released").differ);
    assert_eq!(row("released").values[1], None);
    assert_eq!(row("parameters").group, "Size");
    let text = compare_text(&vault, trained, &models);
    assert!(
        text.contains("Size\n") && text.contains("* Parameters") && text.contains("  Layers"),
        "{text}"
    );
}
