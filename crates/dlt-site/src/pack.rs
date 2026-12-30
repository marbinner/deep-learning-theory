//! A page with everything it depends on, as one Markdown file: the text of the page with each
//! statement it shows written out where the page shows it, the definitions, assumptions and
//! results that those rest on, the symbols, what is known on the subject and in which setting,
//! and the references. It is what a reader gives a language model to ask about the page, and
//! what an agent reads before it changes the page. The site keeps one beside every article
//! and every statement, and the command `pack` prints the same.

use std::collections::BTreeSet;

use dlt_core::analyze::Analysis;
use dlt_core::config::Config;
use dlt_core::model::NoteType;
use dlt_core::vault::{Note, Vault, display_author};

use crate::known::{self, How};

/// Whether the site keeps a pack for this note: for the articles and for the statements.
pub fn has_pack(note: &Note) -> bool {
    note.kind.is_knowledge() || note.kind.is_statement()
}

/// The address of a note's pack, from the root of the site.
pub fn path(note: &Note) -> String {
    path_for_slug(&note.slug)
}

/// The same download under a current or former name of the note.
pub(crate) fn path_for_slug(slug: &str) -> String {
    format!("wiki/{slug}.pack.md")
}

/// Each line of a text as a line of a quoted block.
fn quoted(text: &str) -> String {
    text.lines()
        .map(|line| if line.is_empty() { ">".to_string() } else { format!("> {line}") })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A text without its blocks of declared symbols, which the pack lists in one place, and with
/// a line that says what a `quote` block is.
fn tidied(text: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut in_notation = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("> [!notation]") {
            in_notation = true;
            continue;
        }
        if in_notation && trimmed.starts_with('>') {
            continue;
        }
        in_notation = false;
        if trimmed.starts_with("```quote") {
            out.push("In the words of the source:");
            out.push("");
        }
        out.push(line);
    }
    // No more than one empty line where a block was taken out.
    let mut tidy = String::new();
    let mut empty = 0;
    for line in out {
        empty = if line.trim().is_empty() { empty + 1 } else { 0 };
        if empty < 2 {
            tidy.push_str(line);
            tidy.push('\n');
        }
    }
    tidy.trim().to_string()
}

/// What a statement is, where it comes from and how far it has been checked, in a line.
fn heading(vault: &Vault, i: usize) -> String {
    let note = &vault.notes[i];
    let mut line = format!("**{} ({}).**", note.statement_label(), note.title);
    let source = note.linked("source").first().and_then(|link| vault.resolve(&link.target));
    if let Some(paper) = source {
        let paper = &vault.notes[paper];
        line.push_str(&format!(" {} [[{}]]", paper.cite, paper.name));
        if let Some(locator) = &note.locator {
            line.push_str(&format!(", {locator}"));
        }
        line.push('.');
    } else if note.is_original() {
        line.push_str(" Original to this wiki");
        if let Some(author) = &note.author {
            line.push_str(&format!(", by {author}"));
        }
        line.push_str(": not peer reviewed.");
    }
    if note.kind == NoteType::Conjecture
        && let Some(status) = &note.status
    {
        line.push_str(&format!(" Status: {status}."));
    }
    match (&note.checked_by, note.is_checked()) {
        (Some(checker), true) => line.push_str(&format!(" Checked by {checker}.")),
        _ => line.push_str(" Not checked by anybody but its writers."),
    }
    line
}

/// A statement as the pack shows it: its heading and the statement itself, in a quoted block.
fn statement(vault: &Vault, i: usize) -> String {
    let note = &vault.notes[i];
    let text = tidied(note.statement_parts().statement);
    quoted(&format!("{}\n\n{text}", heading(vault, i)))
}

/// The name that a line embeds, if the line is nothing but an embed: `![[Name]]`.
fn embedded(line: &str) -> Option<&str> {
    let inner = line.trim().strip_prefix("![[")?.strip_suffix("]]")?;
    let name = inner.split(['|', '#']).next()?.trim();
    (!name.is_empty() && !inner.contains("]]")).then_some(name)
}

/// The text of a page with each statement it shows written out, and each figure as a line
/// that says what it shows and where it can be seen.
fn body(cfg: &Config, vault: &Vault, note: &Note) -> String {
    let mut out = String::new();
    let mut lines = tidied(&note.body).lines().map(str::to_string).collect::<Vec<_>>().into_iter();
    while let Some(line) = lines.next() {
        if let Some(target) = embedded(&line).and_then(|name| vault.resolve(name))
            && vault.notes[target].kind.is_statement()
        {
            out.push_str(&statement(vault, target));
            out.push('\n');
            continue;
        }
        if line.trim_start().starts_with("```widget") {
            let (mut id, mut caption) = (String::new(), String::new());
            for inner in lines.by_ref() {
                if inner.trim_start().starts_with("```") {
                    break;
                }
                if let Some(value) = inner.trim().strip_prefix("id:") {
                    id = value.trim().to_string();
                } else if let Some(value) = inner.trim().strip_prefix("caption:") {
                    caption = value.trim().to_string();
                }
            }
            out.push_str(&format!("*Figure, interactive at {}figures/{id}/.* {caption}\n", cfg.base_url));
            continue;
        }
        out.push_str(&line);
        out.push('\n');
    }
    out.trim().to_string()
}

/// The statements that a page rests on and does not show: those that it links to, and
/// everything that these and the statements it shows use, assume or prove with, as far as
/// that goes. Assumptions first, then definitions, results and conjectures, each by title.
fn rests_on(vault: &Vault, an: &Analysis, i: usize) -> Vec<usize> {
    let shown: BTreeSet<usize> = an.embeds[i].iter().copied().collect();
    let mut waiting: Vec<usize> = shown.iter().copied().collect();
    waiting.push(i);
    waiting.extend(
        an.links[i]
            .iter()
            .copied()
            .filter(|&linked| vault.notes[linked].kind.is_statement()),
    );
    let mut seen: BTreeSet<usize> = waiting.iter().copied().collect();
    let mut found: BTreeSet<usize> = seen.iter().copied().filter(|&n| n != i && !shown.contains(&n)).collect();
    while let Some(next) = waiting.pop() {
        if !vault.notes[next].kind.is_statement() {
            continue;
        }
        for property in ["assumes", "uses", "proof-uses"] {
            for other in an.outgoing(next, property) {
                if seen.insert(other) {
                    found.insert(other);
                    waiting.push(other);
                }
            }
        }
    }
    let order = |kind: NoteType| match kind {
        NoteType::Assumption => 0,
        NoteType::Definition => 1,
        NoteType::Result => 2,
        _ => 3,
    };
    let mut found: Vec<usize> = found.into_iter().filter(|&n| vault.notes[n].kind.is_statement()).collect();
    found.sort_by_key(|&n| (order(vault.notes[n].kind), vault.notes[n].title.to_lowercase()));
    found
}

/// A paper as a reference: its key, its authors, year, title, venue and identifiers.
fn reference(paper: &Note) -> String {
    let mut authors: Vec<String> = paper.authors.iter().take(8).map(|author| display_author(author)).collect();
    if paper.authors.len() > 8 {
        authors.push("et al.".to_string());
    }
    let mut line = format!("- [[{}]]: {}", paper.name, authors.join(", "));
    match paper.year {
        Some(year) => line.push_str(&format!(" ({year}). ")),
        None => line.push_str(". "),
    }
    line.push_str(&format!("{}.", paper.title));
    if let Some(venue) = &paper.venue {
        line.push_str(&format!(" {venue}."));
    }
    if let Some(id) = &paper.arxiv {
        line.push_str(&format!(" arXiv:{id}."));
    }
    if let Some(doi) = &paper.doi {
        line.push_str(&format!(" doi:{doi}."));
    }
    if let (None, None, Some(url)) = (&paper.arxiv, &paper.doi, &paper.url) {
        line.push_str(&format!(" {url}"));
    }
    line
}

/// The table of what is known on the subject of an article, as a Markdown table.
fn known_table(vault: &Vault, topic: &known::Topic) -> String {
    let columns: Vec<How> = How::ALL
        .into_iter()
        .filter(|&how| how != How::Conjectured || topic.has(how))
        .collect();
    let mut out = String::from("| Setting |");
    for how in &columns {
        out.push_str(&format!(" {} |", how.heading()));
    }
    out.push_str("\n|---|");
    out.push_str(&"---|".repeat(columns.len()));
    out.push('\n');
    for row in topic.rows() {
        match &row.setting {
            Some(setting) => out.push_str(&format!("| [[{}]] |", setting.name)),
            None => out.push_str("| No setting named |"),
        }
        for &how in &columns {
            let names: Vec<String> = row
                .cell(how)
                .iter()
                .map(|&statement| format!("[[{}]]", vault.notes[statement].name))
                .collect();
            out.push_str(&format!(" {} |", names.join("; ")));
        }
        out.push('\n');
    }
    out
}

/// Lead from a problem to the full statements. A quotation of the statement below
/// leaves out the proof and remarks, and a new result may only link *to* the problem.
fn problem_links(out: &mut String, cfg: &Config, vault: &Vault, an: &Analysis, topic: Option<&known::Topic>, i: usize) {
    let literature: Vec<_> = topic.into_iter().flat_map(|t| t.claims.iter().map(|claim| claim.note)).collect();
    let research = crate::front::research_on(vault, an, i);
    if literature.is_empty() && research.is_empty() {
        return;
    }
    out.push_str("# Evidence and assumptions\n\n");
    out.push_str(
        "Each link opens the full statement with its conditions and any proof, method or remarks. \
        Compare those conditions with the question before applying a result.\n\n",
    );
    for (title, group) in [
        ("Literature", literature),
        ("Original work in this wiki, not peer reviewed", research),
    ] {
        if group.is_empty() {
            continue;
        }
        out.push_str(&format!("## {title}\n\n"));
        for j in group {
            let note = &vault.notes[j];
            let review = note.review.as_deref().unwrap_or("unverified");
            out.push_str(&format!(
                "- [{}]({}{}) ({}, {review})",
                note.title,
                cfg.base_url,
                path(note),
                note.statement_label()
            ));
            if let Some(id) = &note.experiment {
                out.push_str(&format!(" · `dlt reproduce {id}`"));
            }
            out.push('\n');
        }
        out.push('\n');
    }
}

/// The pack of a note.
pub fn pack(cfg: &Config, vault: &Vault, an: &Analysis, topics: &[known::Topic], i: usize) -> String {
    let note = &vault.notes[i];
    let base = &cfg.base_url;
    let mut out = format!("# {}\n\n", note.title);
    let what = if note.kind.is_statement() {
        note.statement_label()
    } else {
        note.kind.label()
    };
    out.push_str(&format!("> {what}. {}\n>\n", note.summary));
    out.push_str(&format!("> Page: {base}wiki/{}/\n", note.slug));
    out.push_str(&format!("> This file: {base}{}\n\n", path(note)));
    if note.kind.is_statement() {
        out.push_str(&format!(
            "This file holds the page \"{}\" of {} with what it depends on: the statement with its other sections, \
             then the definitions, assumptions and results that it rests on, the symbols and the references. \
             `[[Name]]` is a link to the page of that name. A statement begins with what it is, where it comes from \
             and whether anybody but its writers has compared it with its source. Formulas are LaTeX.\n\n",
            note.title, cfg.title
        ));
    } else {
        out.push_str(&format!(
            "This file holds the page \"{}\" of {} with what it depends on: the statements that the page shows, written out where it shows them; \
             the definitions, assumptions and results that those rest on; the symbols; and the references. \
             `[[Name]]` is a link to the page of that name. A statement stands in a quoted block that begins with what it is, \
             where it comes from and whether anybody but its writers has compared it with its source. Formulas are LaTeX.\n\n",
            note.title, cfg.title
        ));
    }
    if note.kind.is_statement() {
        out.push_str(&format!("{}\n\n", heading(vault, i)));
        // Whoever changes a statement changes every page that shows it.
        let mut shown: Vec<&str> = an.embedded_in[i]
            .iter()
            .filter(|&&page| vault.notes[page].kind.is_knowledge())
            .map(|&page| vault.notes[page].name.as_str())
            .collect();
        shown.sort_unstable();
        shown.dedup();
        if !shown.is_empty() {
            let links: Vec<String> = shown.iter().map(|name| format!("[[{name}]]")).collect();
            out.push_str(&format!("Shown on: {}.\n\n", links.join(", ")));
        }
    } else {
        let mut facts: Vec<String> = Vec::new();
        if let Some(status) = &note.status {
            facts.push(format!("How well the field understands the subject: {status}."));
        }
        match (&note.checked_by, note.is_checked()) {
            (Some(checker), true) => facts.push(format!("The page has been checked by {checker}.")),
            _ => facts
                .push("The text of the page has not been checked by anybody but its writers; each statement says for itself.".to_string()),
        }
        out.push_str(&format!("{}\n\n", facts.join(" ")));
    }
    let first: Vec<&str> = note
        .linked("prerequisites")
        .iter()
        .filter_map(|link| vault.resolve(&link.target))
        .map(|n| vault.notes[n].name.as_str())
        .collect();
    if !first.is_empty() {
        let links: Vec<String> = first.iter().map(|name| format!("[[{name}]]")).collect();
        out.push_str(&format!("To read first: {}.\n\n", links.join(", ")));
    }
    // With what those rest on in turn, in an order to read it in, where that is more.
    let path = dlt_core::analyze::reading_path(vault, i);
    if path.iter().any(|n| !first.contains(&vault.notes[*n].name.as_str())) {
        let links: Vec<String> = path.iter().map(|&n| format!("[[{}]]", vault.notes[n].name)).collect();
        out.push_str(&format!(
            "Reading path, each page after what it rests on: {}.\n\n",
            links.join(" → ")
        ));
    }
    out.push_str("---\n\n");
    out.push_str(&body(cfg, vault, note));
    out.push_str("\n\n---\n\n");
    let topic = topics.iter().find(|topic| topic.note == i);
    if note.kind == NoteType::OpenProblem {
        problem_links(&mut out, cfg, vault, an, topic, i);
    }

    // Where a result or a conjecture holds, a row for each part of the setup.
    if crate::conditions::has_setting(note) {
        out.push_str("# Where the statement holds\n\n");
        out.push_str(
            "A row for each part of the setup, with the conditions that the statement holds under there. \
             \"Not recorded\" is a gap in the note and no claim.\n\n",
        );
        out.push_str(&crate::conditions::setting_markdown(vault, an, i));
        out.push('\n');
    }

    let rests = rests_on(vault, an, i);
    if !rests.is_empty() {
        out.push_str("# What the page rests on\n\n");
        out.push_str(if note.kind.is_statement() {
            "The statements that this one links to, uses, assumes or proves with, and what those rest on in turn.\n\n"
        } else {
            "The statements that the page, or a statement it shows, links to, uses, assumes or proves with, and that are not written out above.\n\n"
        });
        for &other in &rests {
            out.push_str(&statement(vault, other));
            out.push_str("\n\n");
        }
    }

    // Every symbol that a formula of the page or of these statements uses, or that they declare.
    let mut notes: BTreeSet<usize> = rests.iter().copied().collect();
    notes.insert(i);
    notes.extend(an.embeds[i].iter().copied());
    let symbols: Vec<usize> = (0..an.notation.entries.len())
        .filter(|&e| notes.contains(&an.notation.entries[e].note) || an.notation.used_by[e].iter().any(|n| notes.contains(n)))
        .collect();
    if !symbols.is_empty() {
        out.push_str("# Symbols\n\n");
        let (wide, local): (Vec<usize>, Vec<usize>) = symbols.iter().partition(|&&e| an.notation.entries[e].global);
        if !wide.is_empty() {
            out.push_str("The same on every page of the wiki:\n\n");
            for e in wide {
                let entry = &an.notation.entries[e];
                out.push_str(&format!("- ${}$ — {}\n", entry.tex, entry.meaning));
            }
            out.push('\n');
        }
        if !local.is_empty() {
            out.push_str("Declared by the notes of this file:\n\n");
            for e in local {
                let entry = &an.notation.entries[e];
                out.push_str(&format!(
                    "- ${}$ — {} (in [[{}]])\n",
                    entry.tex,
                    entry.meaning.trim_end_matches('.'),
                    vault.notes[entry.note].name
                ));
            }
            out.push('\n');
        }
    }

    if note.kind == NoteType::Phenomenon {
        let account = crate::explanations::account(vault, an, topics, i);
        if !account.explanations.is_empty() {
            out.push_str("# Explanations and the evidence\n\n");
            out.push_str(
                "The explanations of this phenomenon that the wiki holds as statements, with the results that are evidence for each and those that cannot hold together with it. \
                 Explanations need not exclude each other. An empty cell means that the wiki records no such result.\n\n",
            );
            out.push_str(&account.markdown(vault));
            out.push('\n');
        }
    }

    if let Some(topic) = topic {
        out.push_str("# What is known, and in which setting\n\n");
        out.push_str(
            "The results and open conjectures on this subject that the wiki holds, by the model system or architecture they are stated for and by how they are known. \
             An empty cell means that the wiki holds no such statement.\n\n",
        );
        out.push_str(&known_table(vault, topic));
        out.push('\n');
    }

    let mut papers: BTreeSet<usize> = an.cites[i].iter().copied().collect();
    for &other in &rests {
        papers.extend(an.cites[other].iter().copied());
    }
    if !papers.is_empty() {
        out.push_str("# References\n\n");
        let mut papers: Vec<&Note> = papers.into_iter().map(|p| &vault.notes[p]).collect();
        papers.sort_by_key(|paper| paper.name.clone());
        for paper in papers {
            out.push_str(&reference(paper));
            out.push('\n');
        }
    }
    out.trim_end().to_string() + "\n"
}
