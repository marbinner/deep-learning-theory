//! Original research by the question it works on. A statement that was first published in the
//! wiki says what it is about. The first open problem among those pages, or else the first
//! article, is its line of work. The page "Original research" lists the lines, and each line
//! has a page with its statements in the order in which they were written: by the date that a
//! statement gives, and within a day by the time of the commit that added it.

use std::collections::BTreeMap;

use dlt_core::model::NoteType;
use dlt_core::vault::Vault;

use crate::history::History;

/// One line of work: the original statements on one question or topic.
#[derive(Clone, Debug)]
pub struct Line {
    /// The open problem or the article that the statements are about.
    pub topic: usize,
    /// Theorems, heuristic results and empirical findings, the oldest first.
    pub results: Vec<usize>,
    /// Conjectures, the oldest first.
    pub conjectures: Vec<usize>,
    /// Definitions and assumptions, by title: the setups that the results are stated in.
    pub setups: Vec<usize>,
}

impl Line {
    /// Every statement of the line: results, then conjectures, then setups.
    pub fn statements(&self) -> impl Iterator<Item = usize> + '_ {
        self.results.iter().chain(&self.conjectures).chain(&self.setups).copied()
    }

    pub fn len(&self) -> usize {
        self.results.len() + self.conjectures.len() + self.setups.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The experiments that statements of the line name, each once, in the order of the results.
    pub fn experiments<'a>(&self, vault: &'a Vault) -> Vec<&'a str> {
        let mut out: Vec<&str> = Vec::new();
        for experiment in self.statements().filter_map(|i| vault.notes[i].experiment.as_deref()) {
            if !out.contains(&experiment) {
                out.push(experiment);
            }
        }
        out
    }

    /// Who wrote the statements, whoever wrote the most first.
    pub fn authors<'a>(&self, vault: &'a Vault) -> Vec<&'a str> {
        let mut count: BTreeMap<&str, usize> = BTreeMap::new();
        for author in self.statements().filter_map(|i| vault.notes[i].author.as_deref()) {
            *count.entry(author).or_default() += 1;
        }
        let mut out: Vec<(&str, usize)> = count.into_iter().collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        out.into_iter().map(|(author, _)| author).collect()
    }

    /// The dates of the first and of the last statement.
    pub fn span<'a>(&self, vault: &'a Vault) -> Option<(&'a str, &'a str)> {
        let dates = || self.statements().filter_map(|i| vault.notes[i].date.as_deref());
        Some((dates().min()?, dates().max()?))
    }

    /// How many results are known in each way, in the order proved, heuristic, empirical.
    pub fn by_rigor(&self, vault: &Vault) -> Vec<(&'static str, usize)> {
        ["proved", "heuristic", "empirical"]
            .into_iter()
            .map(|rigor| {
                let count = self
                    .results
                    .iter()
                    .filter(|&&i| vault.notes[i].rigor.as_deref() == Some(rigor))
                    .count();
                (rigor, count)
            })
            .filter(|(_, count)| *count > 0)
            .collect()
    }
}

/// The line of work of a statement: the first open problem that it is about, or else the first
/// article, or else whatever it names first.
pub fn topic_of(vault: &Vault, statement: usize) -> Option<usize> {
    let about: Vec<usize> = vault.notes[statement]
        .linked("about")
        .iter()
        .filter_map(|link| vault.resolve(&link.target))
        .collect();
    let kind = |i: usize| vault.notes[i].kind;
    about
        .iter()
        .copied()
        .find(|&i| kind(i) == NoteType::OpenProblem)
        .or_else(|| {
            about
                .iter()
                .copied()
                .find(|&i| !kind(i).is_statement() && kind(i) != NoteType::Paper)
        })
        .or_else(|| about.first().copied())
}

/// When a statement was written, for putting statements in order: its date, then the time of
/// the commit that added it, then its title.
pub fn written(vault: &Vault, history: &History, statement: usize) -> (Option<String>, i64, String) {
    let note = &vault.notes[statement];
    let added = history.first_change(&note.display_path).map_or(i64::MAX, |commit| commit.time);
    (note.date.clone(), added, note.title.to_lowercase())
}

/// Every line of work, the one with the most statements first.
pub fn lines(vault: &Vault, history: &History) -> Vec<Line> {
    let mut by_topic: BTreeMap<usize, Line> = BTreeMap::new();
    for (i, note) in vault.notes.iter().enumerate().filter(|(_, note)| note.is_original()) {
        let Some(topic) = topic_of(vault, i) else { continue };
        let line = by_topic.entry(topic).or_insert_with(|| Line {
            topic,
            results: Vec::new(),
            conjectures: Vec::new(),
            setups: Vec::new(),
        });
        match note.kind {
            NoteType::Result => line.results.push(i),
            NoteType::Conjecture => line.conjectures.push(i),
            _ => line.setups.push(i),
        }
    }
    let mut lines: Vec<Line> = by_topic.into_values().collect();
    for line in &mut lines {
        line.results.sort_by_key(|&i| written(vault, history, i));
        line.conjectures.sort_by_key(|&i| written(vault, history, i));
        line.setups.sort_by_key(|&i| vault.notes[i].title.to_lowercase());
    }
    lines.sort_by(|a, b| {
        b.len().cmp(&a.len()).then_with(|| {
            vault.notes[a.topic]
                .title
                .to_lowercase()
                .cmp(&vault.notes[b.topic].title.to_lowercase())
        })
    });
    lines
}
