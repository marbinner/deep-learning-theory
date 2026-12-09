//! The type system of the wiki as data: every type of note, every property with the notes
//! that may have it and the values it takes, every relation with where it starts and where it
//! leads, and the parts of a setup. `dlt schema` prints it. The checks read the same tables in
//! [`crate::model`], so what is printed here is what is enforced.

use std::fmt::Write as _;

use serde_json::{Value, json};

use crate::model::{ARTICLES, Axis, DEFINITION_KIND_VALUES, Form, LINK_PROPS, NoteType, STATEMENTS, VALUE_PROPS, definition_kind_about};

fn keys(types: &[NoteType]) -> Vec<&'static str> {
    types.iter().map(|kind| kind.key()).collect()
}

/// The note types in words: "every note", "articles", or their names.
fn on(types: &[NoteType]) -> String {
    if types.is_empty() || types.len() == NoteType::ALL.len() {
        return "every note".to_string();
    }
    let mut words: Vec<&str> = Vec::new();
    let mut rest: Vec<NoteType> = types.to_vec();
    for (group, name) in [(&ARTICLES[..], "articles"), (&STATEMENTS[..], "statements")] {
        if group.iter().all(|kind| rest.contains(kind)) {
            rest.retain(|kind| !group.contains(kind));
            words.push(name);
        }
    }
    words.extend(keys(&rest));
    words.join(", ")
}

/// The form of a value in words.
pub fn form(form: Form) -> String {
    match form {
        Form::Text => "text".to_string(),
        Form::Texts => "a list of text".to_string(),
        Form::Number => "a whole number".to_string(),
        Form::Date => "a date, as \"YYYY-MM-DD\"".to_string(),
        Form::Choice(values) => format!("one of: {}", values.iter().map(|(key, _)| *key).collect::<Vec<_>>().join(", ")),
        Form::Axes => format!("one or more of: {}", Axis::keys(&Axis::ALL)),
        Form::SetupAxes => format!("one or more of: {}", Axis::keys(&Axis::SETUP)),
        Form::Type => "a note type".to_string(),
        Form::ArticleType => "a type of article".to_string(),
        Form::Figure => "a figure, by the name that `dlt figures` lists".to_string(),
        Form::Experiment => "an experiment, by the name that `dlt experiments` lists".to_string(),
    }
}

fn form_key(form: Form) -> &'static str {
    match form {
        Form::Text => "text",
        Form::Texts => "texts",
        Form::Number => "number",
        Form::Date => "date",
        Form::Choice(_) => "choice",
        Form::Axes => "axes",
        Form::SetupAxes => "axes",
        Form::Type => "type",
        Form::ArticleType => "article-type",
        Form::Figure => "figure",
        Form::Experiment => "experiment",
    }
}

/// The schema as data.
pub fn json() -> Value {
    let types: Vec<Value> = NoteType::ALL
        .iter()
        .map(|kind| {
            json!({
                "type": kind.key(),
                "folder": kind.folder(),
                "what": kind.about(),
                "article": kind.is_knowledge(),
                "statement": kind.is_statement(),
            })
        })
        .collect();
    let properties: Vec<Value> = VALUE_PROPS
        .iter()
        .map(|prop| {
            let values: Vec<Value> = match prop.form {
                Form::Choice(values) => values.iter().map(|(key, label)| json!({ "value": key, "label": label })).collect(),
                Form::Axes => Axis::ALL
                    .iter()
                    .map(|axis| json!({ "value": axis.key(), "label": axis.label() }))
                    .collect(),
                Form::SetupAxes => Axis::SETUP
                    .iter()
                    .map(|axis| json!({ "value": axis.key(), "label": axis.label() }))
                    .collect(),
                _ => Vec::new(),
            };
            json!({
                "key": prop.key,
                "on": if prop.on.is_empty() { keys(&NoteType::ALL) } else { keys(prop.on) },
                "required_on": keys(prop.required),
                "form": form_key(prop.form),
                "values": values,
                "meaning": prop.meaning,
            })
        })
        .collect();
    let relations: Vec<Value> = LINK_PROPS
        .iter()
        .map(|prop| {
            json!({
                "key": prop.key,
                "on": keys(prop.on),
                "to": if prop.targets.is_empty() { keys(&NoteType::ALL) } else { keys(prop.targets) },
                "definition_needs_axis": prop.conditions,
                "definition_kinds": prop.kinds,
                "single": prop.single,
                "reverse": prop.inverse,
                "meaning": prop.meaning,
            })
        })
        .collect();
    let axes: Vec<Value> = Axis::ALL
        .iter()
        .map(|axis| {
            json!({
                "axis": axis.key(),
                "label": axis.label(),
                "fixes": axis.fixes(),
                "setup": axis.is_setup(),
            })
        })
        .collect();
    let kinds: Vec<Value> = DEFINITION_KIND_VALUES
        .iter()
        .map(|(key, label)| json!({ "kind": key, "label": label, "what": definition_kind_about(key) }))
        .collect();
    json!({
        "types": types,
        "properties": properties,
        "relations": relations,
        "axes": axes,
        "definition_kinds": kinds,
        "reference": "wiki/meta/Note types and properties.md",
    })
}

/// The schema as a page of text.
pub fn text() -> String {
    let mut out = String::new();
    out.push_str("Note types (the `type` property; each has its folder)\n");
    for kind in NoteType::ALL {
        let folder = if kind.folder().is_empty() {
            "(vault root)".to_string()
        } else {
            format!("{}/", kind.folder())
        };
        let _ = writeln!(out, "  {:<13} {:<16} {}", kind.key(), folder, kind.about());
    }
    out.push_str("\nProperties that hold a value\n");
    for prop in &VALUE_PROPS {
        let required = if prop.required.is_empty() {
            String::new()
        } else {
            format!("; required on {}", on(prop.required))
        };
        let _ = writeln!(out, "  {:<15} on {}{required}", prop.key, on(prop.on));
        let _ = writeln!(out, "  {:<15} {}: {}", "", form(prop.form), prop.meaning);
    }
    out.push_str("\nRelations (properties that hold links, written as quoted wikilinks)\n");
    for prop in &LINK_PROPS {
        let to = if prop.targets.is_empty() {
            "any note".to_string()
        } else {
            keys(prop.targets).join(", ")
        };
        let axis = if prop.conditions {
            " (a definition only if it has an `axis`)".to_string()
        } else if !prop.kinds.is_empty() {
            format!(" (a definition only if its `kind` is {})", prop.kinds.join(" or "))
        } else {
            String::new()
        };
        let single = if prop.single { ", one link" } else { "" };
        let _ = writeln!(out, "  {:<15} on {}; to {to}{axis}{single}", prop.key, on(prop.on));
        let reverse = prop
            .inverse
            .map(|label| format!(" Shown on the other note as \"{label}\"."))
            .unwrap_or_default();
        let _ = writeln!(out, "  {:<15} {}.{reverse}", "", prop.meaning);
    }
    out.push_str("\nThe parts of a setup (the values of `axis`, `independent-of` and `unreported`)\n");
    for axis in Axis::ALL {
        let _ = writeln!(out, "  {:<15} {}", axis.key(), axis.fixes());
    }
    out.push_str("\nWhat a definition defines (its `kind`)\n");
    for (key, _) in DEFINITION_KIND_VALUES {
        let _ = writeln!(out, "  {:<15} {}", key, definition_kind_about(key));
    }
    out.push_str("\nThe rules in words: wiki/meta/Note types and properties.md\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::allowed_keys;

    /// The reference page is written by hand. It names every property, every value that a
    /// property can take and every part of a setup, so a change to the tables that does not
    /// reach the page fails here.
    #[test]
    fn the_reference_page_names_what_the_tables_hold() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../wiki/meta/Note types and properties.md");
        let page = std::fs::read_to_string(path).expect("the reference page of the wiki");
        let mut missing: Vec<String> = Vec::new();
        let mut named = |word: &str| {
            if !page.contains(&format!("`{word}`")) {
                missing.push(word.to_string());
            }
        };
        for kind in NoteType::ALL.iter().filter(|kind| **kind != NoteType::Home) {
            named(kind.key());
        }
        for prop in &VALUE_PROPS {
            named(prop.key);
            if let Form::Choice(values) = prop.form {
                for (value, _) in values {
                    named(value);
                }
            }
        }
        for prop in &LINK_PROPS {
            named(prop.key);
        }
        for axis in Axis::ALL {
            named(axis.key());
        }
        assert!(missing.is_empty(), "the reference page does not name: {}", missing.join(", "));
    }

    #[test]
    fn the_schema_names_every_property_a_note_can_have() {
        let schema = json();
        let named: Vec<&str> = schema["properties"]
            .as_array()
            .unwrap()
            .iter()
            .chain(schema["relations"].as_array().unwrap())
            .map(|prop| prop["key"].as_str().unwrap())
            .collect();
        for kind in NoteType::ALL {
            for key in allowed_keys(kind) {
                assert!(named.contains(&key), "{key}");
            }
        }
        // A result has the properties of a statement and its own, and none of a paper.
        let result = allowed_keys(NoteType::Result);
        for key in [
            "type",
            "summary",
            "rigor",
            "kind",
            "assumes",
            "independent-of",
            "unreported",
            "review",
            "checked-by",
        ] {
            assert!(result.contains(&key), "{key}");
        }
        assert!(!result.contains(&"authors") && !result.contains(&"axis") && !result.contains(&"lists"));
        // A condition has an axis, and a paper has neither an axis nor a kind.
        assert!(allowed_keys(NoteType::Assumption).contains(&"axis") && allowed_keys(NoteType::Definition).contains(&"axis"));
        assert!(allowed_keys(NoteType::Definition).contains(&"kind") && !allowed_keys(NoteType::Assumption).contains(&"kind"));
        assert!(!allowed_keys(NoteType::Paper).contains(&"axis"));
        assert_eq!(schema["axes"].as_array().unwrap().len(), 8);
        let text = text();
        for axis in Axis::ALL {
            assert!(text.contains(axis.key()));
        }
    }
}
