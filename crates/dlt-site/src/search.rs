//! What can be searched for: every note, every page that is planned, every figure and the
//! pages of the site itself, as entries of the search index.

use dlt_core::analyze::Analysis;
use dlt_core::config::built_pages;
use dlt_core::model::NoteType;
use dlt_core::vault::{Note, Vault};
use dlt_search::{Entry, Group, Index};

/// The address of a note's page, from the root of the site.
pub fn page_path(note: &Note) -> String {
    match note.kind {
        NoteType::Home => String::new(),
        _ => format!("wiki/{}/", note.slug),
    }
}

/// The key by which a search is narrowed to the pages that nobody has written, to the
/// figures, and to the pages of the site.
pub const PLANNED: &str = "planned";
pub const FIGURE: &str = "figure";
pub const SITE: &str = "site";

/// The headings of a note and its running text, from its Markdown: without the formulas,
/// whose commands are not words, and without the marks of links and callouts.
pub fn prose(body: &str) -> (Vec<String>, String) {
    let mut headings = Vec::new();
    let mut text = String::with_capacity(body.len());
    let mut in_display = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix('#') {
            headings.push(heading.trim_start_matches('#').trim().to_string());
            continue;
        }
        // A formula on lines of its own.
        if trimmed.starts_with("$$") {
            in_display = !(in_display || trimmed.len() > 2 && trimmed.ends_with("$$"));
            continue;
        }
        if in_display || trimmed.starts_with("```") || trimmed.starts_with("id:") {
            continue;
        }
        // The caption of a figure is text; the word that announces it is not.
        let line = trimmed.strip_prefix("caption:").unwrap_or(line);
        let mut in_formula = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                // A dollar sign that is meant as one.
                '\\' if chars.peek() == Some(&'$') => {
                    chars.next();
                }
                '$' => in_formula = !in_formula,
                _ if in_formula => {}
                // `[!claim]` at the start of a callout says what kind it is.
                '[' if chars.peek() == Some(&'!') => {
                    for inside in chars.by_ref() {
                        if inside == ']' {
                            break;
                        }
                    }
                }
                // The address of a link is not text.
                ']' if chars.peek() == Some(&'(') => {
                    for inside in chars.by_ref() {
                        if inside == ')' {
                            break;
                        }
                    }
                    text.push(' ');
                }
                '[' | ']' | '|' | '*' | '_' | '`' | '>' | '!' => text.push(' '),
                _ => text.push(c),
            }
        }
        text.push('\n');
    }
    (headings, text)
}

/// Everything that can be found. A note counts a little more the more notes link to it.
pub fn entries(vault: &Vault, an: &Analysis) -> Vec<Entry> {
    let mut entries: Vec<Entry> = vault
        .notes
        .iter()
        .enumerate()
        .filter(|(_, note)| note.kind != NoteType::Home)
        .map(|(i, note)| {
            let (headings, text) = prose(&note.body);
            let paper = note.kind == NoteType::Paper;
            let (group, weight) = match note.kind {
                NoteType::Paper => (Group::Paper, 0.9),
                kind if kind.is_statement() => (Group::Statement, 1.0),
                NoteType::Hub => (Group::Page, 1.2),
                // The pages about the wiki itself are rarely what a reader is after.
                NoteType::Meta => (Group::Page, 0.6),
                _ => (Group::Page, 1.15),
            };
            let mut names = Vec::new();
            if paper {
                names.push(note.name.clone());
                names.extend(note.authors.iter().cloned());
                names.extend(note.year.map(|year| year.to_string()));
                names.extend(note.venue.clone());
                names.extend(note.arxiv.clone());
            } else if note.name != note.title {
                names.push(note.name.clone());
            }
            Entry {
                title: if paper {
                    format!("{}: {}", note.cite, note.title)
                } else {
                    note.title.clone()
                },
                kind: if let Some(family) = note.family {
                    format!("{}: {}", note.statement_label(), family.one.to_lowercase())
                } else if note.kind.is_statement() {
                    note.statement_label().to_string()
                } else {
                    note.kind.label().to_string()
                },
                key: note.kind.key().to_string(),
                group: Some(group),
                address: page_path(note),
                file: note.display_path.clone(),
                summary: note.summary.clone(),
                aliases: note.aliases.clone(),
                names,
                headings,
                text,
                weight: weight * (1.0 + 0.03 * (1.0 + an.backlinks[i].len() as f32).ln()),
            }
        })
        .collect();
    entries.extend(
        an.wanted
            .values()
            .filter(|wanted| !wanted.listed_on.is_empty())
            .map(|wanted| Entry {
                title: wanted.name.clone(),
                kind: "Not written yet".to_string(),
                key: PLANNED.to_string(),
                group: Some(Group::Planned),
                address: format!("wanted/#{}", wanted.slug),
                summary: wanted.gloss.clone().unwrap_or_default(),
                weight: 0.8,
                ..Entry::default()
            }),
    );
    entries.extend(dlt_figures::all().iter().map(|figure| {
        Entry {
            title: figure.title_text(),
            kind: figure.kind().to_string(),
            key: FIGURE.to_string(),
            group: Some(Group::Figure),
            address: format!("figures/{}/", figure.id),
            file: figure.file.to_string(),
            // How it is computed is long: its first sentence says what is shown.
            summary: figure
                .about_text()
                .split_inclusive(". ")
                .next()
                .unwrap_or_default()
                .trim()
                .to_string(),
            names: vec![figure.id.to_string()],
            text: figure.about_text(),
            weight: 0.95,
            ..Entry::default()
        }
    }));
    entries.extend(built_pages(vault.hub_of(NoteType::OpenProblem).is_some()).map(|page| Entry {
        title: page.title.to_string(),
        kind: "Page of the site".to_string(),
        key: SITE.to_string(),
        group: Some(Group::Site),
        address: page.path.to_string(),
        summary: page.about.to_string(),
        weight: 0.9,
        ..Entry::default()
    }));
    // The page of each part of a setup, with the conditions on it.
    entries.extend(dlt_core::model::Axis::ALL.into_iter().map(|axis| Entry {
        title: crate::conditions::axis_title(axis),
        kind: "Page of the site".to_string(),
        key: SITE.to_string(),
        group: Some(Group::Site),
        address: crate::conditions::axis_path(axis),
        summary: crate::conditions::axis_about(axis),
        names: vec![axis.key().to_string()],
        weight: 0.9,
        ..Entry::default()
    }));
    // The table of each family of the catalogue.
    entries.extend(dlt_core::model::FAMILIES.iter().map(|family| Entry {
        title: family.label.to_string(),
        kind: "Catalogue".to_string(),
        key: SITE.to_string(),
        group: Some(Group::Site),
        address: crate::catalogue::family_path(family),
        summary: family.about.to_string(),
        names: vec![family.key.to_string(), family.one.to_string()],
        weight: 0.95,
        ..Entry::default()
    }));
    entries
}

pub fn index(vault: &Vault, an: &Analysis) -> Index {
    Index::build(entries(vault, an))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_running_text_of_a_note_is_its_words_without_formulas_and_marks() {
        let (headings, text) = prose(
            "> [!claim]\n> The risk $R(\\hat f)$ falls, see [[Double descent|the peak]] and [a paper](https://example.org/x).\n\n## The phenomenon\n\n$$\n\\frac{1}{n}\n$$\n\n![[Some result]]\n\n```widget\nid: least-squares\ncaption: The **error** costs \\$5.\n```\n$$a = b$$\nLast line.",
        );
        assert_eq!(headings, ["The phenomenon"]);
        let words: Vec<&str> = text.split_whitespace().collect();
        assert_eq!(
            words.join(" "),
            "The risk falls, see Double descent the peak and a paper . Some result The error costs 5. Last line."
        );
    }
}
