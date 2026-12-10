//! The entries of the catalogue: definitions with a `family`. This module holds the value that
//! an entry gives a property of its family, says it in words for a page, a terminal or a
//! program, and puts entries of one family side by side, property by property. The families
//! and their properties are the table [`crate::model::FAMILIES`]; the values are read from the
//! front matter with the rest of a note, in [`crate::vault`].

use serde_json::{Value, json};

use crate::model::{FAMILIES, Family, FamilyProp, Form, NoteType, value_label};
use crate::vault::{LinkRef, Note, Vault, norm};

/// The value that an entry gives one property of its family.
#[derive(Clone, Debug)]
pub enum Datum {
    YesNo(bool),
    /// The key of one value of the list.
    Choice(String),
    /// The keys of one or more values of the list, as the note gives them.
    Choices(Vec<String>),
    Count(u64),
    Amount(f64),
    Text(String),
    /// "YYYY-MM" or "YYYY-MM-DD".
    Month(String),
    Address(String),
    /// LaTeX, without dollar signs.
    Formula(String),
    /// Entries of the catalogue, written or planned.
    Links(Vec<LinkRef>),
}

/// A number of things, as it is read: "61", "129,280".
pub fn count_words(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (k, digit) in digits.chars().enumerate() {
        if k > 0 && (digits.len() - k).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// A large number, as it is read: "671 B" for 6.71e11, "14.8 T" for 1.48e13, "50,000" for 5e4.
/// Below a million it is written in full.
pub fn amount_words(amount: f64) -> String {
    const UNITS: [(f64, &str); 4] = [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1.0, "")];
    if amount < 1e6 {
        return if amount.fract() == 0.0 {
            count_words(amount as u64)
        } else {
            trimmed(amount, 3)
        };
    }
    let (scale, unit) = UNITS.iter().find(|(scale, _)| amount >= *scale).copied().unwrap_or((1.0, ""));
    let value = amount / scale;
    // Three significant digits: 671, 14.8, 1.52.
    let decimals = if value >= 100.0 {
        0
    } else if value >= 10.0 {
        1
    } else {
        2
    };
    format!("{} {unit}", trimmed(value, decimals))
}

/// A number with at most `decimals` places after the point, and no zeros at the end.
fn trimmed(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    }
}

impl Datum {
    /// The value in words, for a terminal or a page: "Yes", "Queries and keys", "671 B".
    /// A link is the title of the entry it names, or the name as written for a planned one.
    pub fn words(&self, prop: &FamilyProp, vault: &Vault) -> String {
        let label = |key: &str| match prop.form {
            Form::Choice(values) | Form::Choices(values) => value_label(values, key).unwrap_or(key).to_string(),
            _ => key.to_string(),
        };
        match self {
            Datum::YesNo(true) => "Yes".to_string(),
            Datum::YesNo(false) => "No".to_string(),
            Datum::Choice(key) => label(key),
            Datum::Choices(keys) => keys.iter().map(|key| label(key)).collect::<Vec<_>>().join(", "),
            Datum::Count(count) => count_words(*count),
            Datum::Amount(amount) => amount_words(*amount),
            Datum::Text(text) | Datum::Month(text) | Datum::Address(text) | Datum::Formula(text) => text.clone(),
            Datum::Links(links) => links
                .iter()
                .map(|link| match vault.resolve(&link.target) {
                    Some(i) => entry_name(&vault.notes[i]).to_string(),
                    None => link.target.clone(),
                })
                .collect::<Vec<_>>()
                .join(", "),
        }
    }

    /// What two values are compared by: the same for two values that say the same, whatever
    /// the order of a list, the case of a text or the spelling of a link.
    pub fn key(&self, vault: &Vault) -> String {
        let sorted = |mut items: Vec<String>| {
            items.sort();
            items.join("\n")
        };
        match self {
            Datum::YesNo(yes) => yes.to_string(),
            Datum::Choice(key) => key.clone(),
            Datum::Choices(keys) => sorted(keys.clone()),
            Datum::Count(count) => count.to_string(),
            Datum::Amount(amount) => amount.to_string(),
            Datum::Text(text) => norm(text),
            Datum::Month(text) | Datum::Address(text) => text.clone(),
            Datum::Formula(tex) => tex.split_whitespace().collect(),
            Datum::Links(links) => sorted(
                links
                    .iter()
                    .map(|link| match vault.resolve(&link.target) {
                        Some(i) => vault.notes[i].name.to_lowercase(),
                        None => norm(&link.target),
                    })
                    .collect(),
            ),
        }
    }

    /// The number by which a column of numbers is sorted, where the value is one.
    pub fn number(&self) -> Option<f64> {
        match self {
            Datum::Count(count) => Some(*count as f64),
            Datum::Amount(amount) => Some(*amount),
            _ => None,
        }
    }

    /// The value as data: a yes or no as a boolean, a number as a number, a link as the name of
    /// the note it leads to.
    pub fn json(&self, vault: &Vault) -> Value {
        match self {
            Datum::YesNo(yes) => json!(yes),
            Datum::Choice(key) => json!(key),
            Datum::Choices(keys) => json!(keys),
            Datum::Count(count) => json!(count),
            Datum::Amount(amount) => json!(amount),
            Datum::Text(text) | Datum::Month(text) | Datum::Address(text) | Datum::Formula(text) => json!(text),
            Datum::Links(links) => json!(
                links
                    .iter()
                    .map(|link| vault
                        .resolve(&link.target)
                        .map_or(link.target.clone(), |i| vault.notes[i].name.clone()))
                    .collect::<Vec<_>>()
            ),
        }
    }
}

/// The name of an entry where the catalogue names it: without the " (definition)" that tells
/// a definition from an article of the same name.
pub fn entry_name(note: &Note) -> &str {
    note.title.strip_suffix(" (definition)").unwrap_or(&note.title)
}

/// The entries of a family, by name.
pub fn entries(vault: &Vault, family: &Family) -> Vec<usize> {
    let mut found: Vec<usize> = (0..vault.notes.len())
        .filter(|&i| vault.notes[i].kind == NoteType::Definition && vault.notes[i].family.is_some_and(|f| f.key == family.key))
        .collect();
    found.sort_by_key(|&i| entry_name(&vault.notes[i]).to_lowercase());
    found
}

/// The year of an entry: the year of the paper that is its source.
pub fn year(vault: &Vault, note: &Note) -> Option<i64> {
    let paper = note.linked("source").first().and_then(|link| vault.resolve(&link.target))?;
    vault.notes[paper].year
}

/// One property of a family, for entries side by side.
pub struct Row {
    pub group: &'static str,
    pub prop: &'static FamilyProp,
    /// The value of each entry, in words, where it gives one.
    pub values: Vec<Option<String>>,
    /// Whether the entries that give a value do not all give the same. A value that an entry
    /// leaves out is not known, and differs from nothing.
    pub differ: bool,
}

/// Entries of one family side by side: a row for each property of the family, in its order.
pub fn compare(vault: &Vault, family: &Family, entries: &[usize]) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut at = 0;
    for group in family.groups {
        for prop in group.props {
            let given: Vec<Option<&Datum>> = entries
                .iter()
                .map(|&i| vault.notes[i].values.get(at).and_then(Option::as_ref))
                .collect();
            let mut keys: Vec<String> = given.iter().flatten().map(|datum| datum.key(vault)).collect();
            keys.sort();
            keys.dedup();
            rows.push(Row {
                group: group.label,
                prop,
                values: given.iter().map(|datum| datum.map(|datum| datum.words(prop, vault))).collect(),
                differ: keys.len() > 1,
            });
            at += 1;
        }
    }
    rows
}

/// Entries of one family side by side, as text for a terminal: a column for each entry, a row
/// for each property in the groups of the family, and `*` before a property in which the
/// entries differ. A dash is a value that an entry does not give.
pub fn compare_text(vault: &Vault, family: &Family, entries: &[usize]) -> String {
    let rows = compare(vault, family, entries);
    let names: Vec<&str> = entries.iter().map(|&i| entry_name(&vault.notes[i])).collect();
    let width = |text: &str| text.chars().count();
    let label_width = rows.iter().map(|row| width(row.prop.label)).max().unwrap_or(0).max(8) + 4;
    let widths: Vec<usize> = (0..entries.len())
        .map(|k| {
            rows.iter()
                .map(|row| row.values[k].as_deref().map_or(1, width))
                .chain([width(names[k])])
                .max()
                .unwrap_or(1)
                .min(40)
        })
        .collect();
    let cell = |text: &str, wide: usize| {
        let text: String = if width(text) > wide {
            text.chars().take(wide - 1).chain(['…']).collect()
        } else {
            text.to_string()
        };
        format!("{text:<wide$}")
    };
    let mut out = String::new();
    out.push_str(&format!(
        "{}: {} side by side; * marks a property in which they differ, and - one that an entry does not give\n\n",
        family.label,
        names.join(", ")
    ));
    let line = |label: String, values: Vec<String>| -> String {
        let mut text = format!("{label:<label_width$}");
        for (value, &wide) in values.iter().zip(&widths) {
            text.push_str(&cell(value, wide));
            text.push_str("  ");
        }
        text.trim_end().to_string() + "\n"
    };
    out.push_str(&line(String::new(), names.iter().map(|name| name.to_string()).collect()));
    let mut group = "";
    for row in &rows {
        if family.is_grouped() && row.group != group {
            group = row.group;
            out.push_str(&format!("{group}\n"));
        }
        let mark = if row.differ { "* " } else { "  " };
        let values = row
            .values
            .iter()
            .map(|value| value.clone().unwrap_or_else(|| "-".to_string()))
            .collect();
        out.push_str(&line(format!("{mark}{}", row.prop.label), values));
    }
    let differ = rows.iter().filter(|row| row.differ).count();
    out.push_str(&format!(
        "\n{differ} of {} properties differ between the entries that give them\n",
        rows.len()
    ));
    out
}

/// Entries of one family side by side, as data.
pub fn compare_json(vault: &Vault, family: &Family, entries: &[usize]) -> Value {
    let rows = compare(vault, family, entries);
    let mut groups: Vec<Value> = Vec::new();
    for group in family.groups {
        let props: Vec<Value> = rows
            .iter()
            .filter(|row| row.group == group.label)
            .map(|row| {
                let at = family.position(row.prop.key).unwrap_or(0);
                let values: Vec<Value> = entries
                    .iter()
                    .map(|&i| {
                        vault.notes[i]
                            .values
                            .get(at)
                            .and_then(Option::as_ref)
                            .map_or(Value::Null, |datum| datum.json(vault))
                    })
                    .collect();
                json!({
                    "key": row.prop.key,
                    "label": row.prop.label,
                    "values": values,
                    "words": row.values,
                    "differ": row.differ,
                })
            })
            .collect();
        groups.push(json!({ "group": group.label, "properties": props }));
    }
    json!({
        "family": family.key,
        "entries": entries.iter().map(|&i| vault.notes[i].name.as_str()).collect::<Vec<_>>(),
        "groups": groups,
        "about": "Entries of one family of the catalogue side by side. `values` holds what each entry gives, in the order of `entries`, and null where it gives nothing; `differ` says whether the entries that give a value do not all give the same.",
    })
}

/// The families that have a property of this name.
pub fn families_with(key: &str) -> Vec<&'static str> {
    FAMILIES
        .iter()
        .filter(|family| family.props().any(|prop| prop.key == key))
        .map(|family| family.key)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_as_they_are_read() {
        assert_eq!(amount_words(6.71e11), "671 B");
        assert_eq!(amount_words(3.7e10), "37 B");
        assert_eq!(amount_words(1.48e13), "14.8 T");
        assert_eq!(amount_words(1.5e9), "1.5 B");
        assert_eq!(amount_words(2e6), "2 M");
        assert_eq!(amount_words(50000.0), "50,000");
        assert_eq!(amount_words(0.5), "0.5");
        assert_eq!(count_words(129280), "129,280");
        assert_eq!(count_words(61), "61");
        assert_eq!(count_words(1000), "1,000");
    }

    #[test]
    fn every_property_of_a_family_is_named_once_and_every_link_names_a_family() {
        for family in &FAMILIES {
            let mut keys: Vec<&str> = family.props().map(|prop| prop.key).collect();
            let all = keys.len();
            keys.sort_unstable();
            keys.dedup();
            assert_eq!(keys.len(), all, "{} names a property twice", family.key);
            assert!(!family.groups.is_empty());
            assert!(crate::model::value_label(&crate::model::DEFINITION_KIND_VALUES, family.kind).is_some());
            assert!(!family.needs_axis || !family.axis.is_empty(), "{}", family.key);
            for prop in family.props() {
                if let Form::Entries { families, .. } = prop.form {
                    for key in families {
                        assert!(crate::model::family(key).is_some(), "{}: {key}", prop.key);
                    }
                }
                // A property of a family does not take the name of one that every definition has.
                assert!(
                    !crate::model::allowed_keys(NoteType::Definition).contains(&prop.key),
                    "{}",
                    prop.key
                );
            }
        }
    }
}
