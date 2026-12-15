//! What is open: the questions that the field has not answered, and how far the wiki has each
//! of them. A problem is a page of the type `open-problem`, written or planned by a hub. An
//! open conjecture is a statement that nobody has proved or refuted. For each, the wiki knows
//! what states it precisely, what is known so far and how, what speaks for it and against it,
//! and what can be run again. For the page "Open problems", which is the hub that lists them,
//! and the command `open`.

use std::collections::BTreeSet;

use dlt_core::analyze::Analysis;
use dlt_core::model::NoteType;
use dlt_core::vault::{Note, Vault};

use crate::known::{self, How, Setting};

/// An open problem: a page of that type, or one that a hub plans.
pub struct Problem {
    pub name: String,
    /// The page, if it is written.
    pub note: Option<usize>,
    /// The question in a sentence: the summary of the page, or what the hub says of it.
    pub says: String,
    /// The open conjectures that the page shows or that name it in `about`: what states the
    /// question precisely. Those of the literature first, then the wiki's own.
    pub conjectures: Vec<usize>,
    /// The statements of the literature on it, counted by how they are known, in the order
    /// of [`How::ALL`].
    pub known: [usize; 4],
    /// The experiments that a statement on it names: what can be run again.
    pub experiments: Vec<&'static str>,
    /// The wiki's own work on it: original statements that name it in `about`.
    pub research: Vec<usize>,
}

impl Problem {
    pub fn written(&self) -> bool {
        self.note.is_some()
    }
}

/// An open conjecture, with what bears on it.
pub struct Conjecture {
    pub note: usize,
    pub settings: Vec<Setting>,
    /// The articles that show it or that it names.
    pub topics: Vec<usize>,
    /// The results and conjectures that are evidence for it.
    pub supported_by: Vec<usize>,
    /// Those that cannot hold together with it.
    pub contradicted_by: Vec<usize>,
    /// The experiment it names.
    pub experiment: Option<&'static str>,
}

/// A conjecture that is no longer open, with the results that settled it.
pub struct Settled {
    pub note: usize,
    pub proved: bool,
    pub by: Vec<usize>,
}

pub struct Front {
    /// The written problems by title, then the planned ones, the most linked first.
    pub problems: Vec<Problem>,
    /// The open conjectures of the literature, by title.
    pub conjectures: Vec<Conjecture>,
    /// The open conjectures that were made in this wiki, by title.
    pub own: Vec<Conjecture>,
    pub settled: Vec<Settled>,
}

fn is_open(note: &Note) -> bool {
    note.kind == NoteType::Conjecture && note.status.as_deref() == Some("open")
}

/// The experiment that a note names, if there is one of that name.
fn experiment(note: &Note) -> Option<&'static str> {
    let id = note.experiment.as_deref()?;
    dlt_experiments::find(id).map(|experiment| experiment.id)
}

/// The results that settled a conjecture: those that imply one that is proved, and those
/// that contradict one that is refuted.
pub fn settled_by(vault: &Vault, an: &Analysis, i: usize) -> Vec<usize> {
    let note = &vault.notes[i];
    let mut by: Vec<usize> = match note.status.as_deref() {
        Some("proved") => an.incoming(i, "implies"),
        Some("refuted") => {
            let mut both = an.incoming(i, "contradicts");
            both.extend(an.outgoing(i, "contradicts"));
            both
        }
        _ => Vec::new(),
    };
    by.retain(|&other| vault.notes[other].kind == NoteType::Result);
    by.sort_unstable();
    by.dedup();
    by
}

fn conjecture(vault: &Vault, an: &Analysis, i: usize) -> Conjecture {
    let by_title = |notes: &mut Vec<usize>| {
        notes.sort_by_key(|&n| vault.notes[n].title.to_lowercase());
        notes.dedup();
    };
    let mut supported_by = an.incoming(i, "supports");
    by_title(&mut supported_by);
    let mut contradicted_by = an.incoming(i, "contradicts");
    contradicted_by.extend(an.outgoing(i, "contradicts"));
    by_title(&mut contradicted_by);
    Conjecture {
        note: i,
        settings: known::settings(vault, an, i),
        topics: known::articles_of(vault, an, i),
        supported_by,
        contradicted_by,
        experiment: experiment(&vault.notes[i]),
    }
}

pub fn front(vault: &Vault, an: &Analysis) -> Front {
    let notes = &vault.notes;
    let topics = known::topics(vault, an);
    let title = |i: usize| notes[i].title.to_lowercase();

    let mut open: Vec<usize> = (0..notes.len()).filter(|&i| is_open(&notes[i])).collect();
    open.sort_by_key(|&i| title(i));
    let (own, published): (Vec<usize>, Vec<usize>) = open.iter().partition(|&&i| notes[i].is_original());

    let mut problems: Vec<Problem> = Vec::new();
    let mut written: Vec<usize> = (0..notes.len()).filter(|&i| notes[i].kind == NoteType::OpenProblem).collect();
    written.sort_by_key(|&i| title(i));
    for i in written {
        // Everything that is on the subject: what the page shows and what names it.
        let mut on: BTreeSet<usize> = an.embeds[i].iter().copied().collect();
        on.extend(an.incoming(i, "about"));
        let mut conjectures: Vec<usize> = published.iter().chain(&own).copied().filter(|c| on.contains(c)).collect();
        conjectures.dedup();
        let mut counts = [0; 4];
        if let Some(topic) = topics.iter().find(|topic| topic.note == i) {
            for claim in &topic.claims {
                counts[claim.how.column()] += 1;
            }
        }
        let mut experiments: Vec<&'static str> = on.iter().filter_map(|&s| experiment(&notes[s])).collect();
        experiments.sort_unstable();
        experiments.dedup();
        let mut research: Vec<usize> = an.incoming(i, "about").into_iter().filter(|&s| notes[s].is_original()).collect();
        research.sort_by_key(|&s| title(s));
        research.dedup();
        problems.push(Problem {
            name: notes[i].name.clone(),
            note: Some(i),
            says: notes[i].summary.clone(),
            conjectures,
            known: counts,
            experiments,
            research,
        });
    }
    let mut planned: Vec<_> = an.wanted.values().filter(|page| page.kind == NoteType::OpenProblem).collect();
    planned.sort_by(|a, b| {
        b.linked_from
            .len()
            .cmp(&a.linked_from.len())
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    for page in planned {
        problems.push(Problem {
            name: page.name.clone(),
            note: None,
            says: page.gloss.clone().unwrap_or_default(),
            conjectures: Vec::new(),
            known: [0; 4],
            experiments: Vec::new(),
            research: Vec::new(),
        });
    }

    let mut settled: Vec<Settled> = (0..notes.len())
        .filter(|&i| notes[i].kind == NoteType::Conjecture)
        .filter_map(|i| match notes[i].status.as_deref() {
            Some("proved") => Some((i, true)),
            Some("refuted") => Some((i, false)),
            _ => None,
        })
        .map(|(i, proved)| Settled {
            note: i,
            proved,
            by: settled_by(vault, an, i),
        })
        .collect();
    settled.sort_by_key(|entry| title(entry.note));

    Front {
        problems,
        conjectures: published.into_iter().map(|i| conjecture(vault, an, i)).collect(),
        own: own.into_iter().map(|i| conjecture(vault, an, i)).collect(),
        settled,
    }
}

/// The ways in which the statements of the literature on a problem are known, with their
/// numbers: "2 proved, 1 empirical". Empty if the wiki holds none.
pub fn known_words(counts: &[usize; 4]) -> String {
    How::ALL
        .iter()
        .filter(|how| counts[how.column()] > 0)
        .map(|how| format!("{} {}", counts[how.column()], how.key()))
        .collect::<Vec<_>>()
        .join(", ")
}
