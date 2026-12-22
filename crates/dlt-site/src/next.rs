//! What to do next, as far as the notes themselves can tell. The wiki grows by whole pages, and
//! `wanted` lists those. What makes it useful for research is what stands between the pages: an
//! explanation that has been tested, two findings that have been compared, a problem that has a
//! precise form. Each of these leaves a mark in the relations of the notes, and so does its
//! absence. The command `next` lists the absences as tasks, each with what to do about it.

use std::collections::BTreeSet;

use dlt_core::analyze::Analysis;
use dlt_core::model::NoteType;
use dlt_core::vault::Vault;
use serde_json::{Value, json};

use crate::explanations::{self, Standing};
use crate::known::{self, Topic};

/// What kind of work a task is. The order is that of the list: what decides between
/// explanations stands before what only makes a question sharper.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// An explanation with evidence for it and against it.
    Contested,
    /// An explanation that no result supports or contradicts.
    Untested,
    /// One result says that something occurs in a setting and another that it does not.
    Opposed,
    /// A phenomenon that no statement explains.
    Unexplained,
    /// Original work that other statements rest on and nobody has checked.
    Unchecked,
    /// An open problem that no conjecture states precisely.
    Unstated,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Contested,
        Kind::Untested,
        Kind::Opposed,
        Kind::Unexplained,
        Kind::Unchecked,
        Kind::Unstated,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Kind::Contested => "contested",
            Kind::Untested => "untested",
            Kind::Opposed => "opposed",
            Kind::Unexplained => "unexplained",
            Kind::Unchecked => "unchecked",
            Kind::Unstated => "unstated",
        }
    }

    /// What the tasks of this kind have in common.
    pub fn heading(self) -> &'static str {
        match self {
            Kind::Contested => "Explanations with evidence on both sides",
            Kind::Untested => "Explanations that no result tests",
            Kind::Opposed => "Results that say opposite things of one setting",
            Kind::Unexplained => "Phenomena with results and no explanation written as a statement",
            Kind::Unchecked => "Original work that other statements rest on and nobody has checked",
            Kind::Unstated => "Open problems that no conjecture states precisely",
        }
    }

    /// What to do about a task of this kind.
    pub fn how(self) -> &'static str {
        match self {
            Kind::Contested => {
                "Read both sides with `dlt compare`. Say in the conjecture under which conditions it holds, state the difference as a conjecture of its own, or run the experiment that decides."
            }
            Kind::Untested => {
                "Find a result that tests a prediction of it, in the wiki or in the literature, and name the explanation in its `supports` or `contradicts`; or run the test as an experiment."
            }
            Kind::Opposed => {
                "Compare the two with `dlt compare`. If they cannot both hold as stated, one names the other in `contradicts`; if a condition tells them apart, both say so in `assumes`, and the article explains it."
            }
            Kind::Unexplained => {
                "Write each explanation that the literature gives as a conjecture with `explains`, and name it in the `supports` or `contradicts` of the results that test it."
            }
            Kind::Unchecked => "Verify the proof or run the experiment again, as \"Checking somebody else's page\" in Contributing says.",
            Kind::Unstated => "Find where the literature states it as a conjecture, or state one with its evidence as original work.",
        }
    }
}

/// One thing to do.
pub struct Task {
    pub kind: Kind,
    /// The notes it is about, the one to begin with first.
    pub notes: Vec<usize>,
    /// The articles it is on.
    pub on: Vec<usize>,
    /// What there is to see: how much evidence, in which setting, how much rests on it.
    pub why: String,
    /// How much it matters: within a kind, the tasks with the most come first.
    weight: usize,
}

fn counted(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Results on one subject, of which one says that it occurs and the other that it does not, in
/// a setting that both name, and which no relation connects.
fn opposed(vault: &Vault, an: &Analysis) -> Vec<Task> {
    const TIES: [&str; 6] = ["contradicts", "supports", "generalizes", "implies", "uses", "proof-uses"];
    let tied = |a: usize, b: usize| {
        TIES.iter()
            .any(|key| an.outgoing(a, key).contains(&b) || an.outgoing(b, key).contains(&a))
            || an.links[a].contains(&b)
            || an.links[b].contains(&a)
    };
    let results = |subject: usize, key: &str| {
        let mut found = an.incoming(subject, key);
        found.retain(|&n| vault.notes[n].kind == NoteType::Result);
        found
    };
    let mut tasks = Vec::new();
    for subject in 0..vault.notes.len() {
        let excluding = results(subject, "excludes");
        if excluding.is_empty() {
            continue;
        }
        let showing = results(subject, "shows");
        for &not in &excluding {
            let settings = known::settings(vault, an, not);
            for &occurs in &showing {
                let shared: Vec<String> = known::settings(vault, an, occurs)
                    .into_iter()
                    .filter(|setting| settings.contains(setting))
                    .map(|setting| setting.name)
                    .collect();
                if shared.is_empty() || occurs == not || tied(occurs, not) {
                    continue;
                }
                tasks.push(Task {
                    kind: Kind::Opposed,
                    notes: vec![occurs, not],
                    on: vec![subject],
                    why: format!(
                        "the first says that {} occurs in {}, the second that it does not",
                        vault.notes[subject].title,
                        shared.join(" and ")
                    ),
                    weight: shared.len(),
                });
            }
        }
    }
    tasks
}

/// Every task, by kind, and within a kind the ones that matter most first.
pub fn tasks(vault: &Vault, an: &Analysis, topics: &[Topic]) -> Vec<Task> {
    let notes = &vault.notes;
    let mut tasks = opposed(vault, an);
    for account in explanations::accounts(vault, an, topics) {
        let results = topics
            .iter()
            .find(|topic| topic.note == account.phenomenon)
            .map_or(0, |topic| topic.claims.len());
        if account.explanations.is_empty() {
            if results > 0 {
                tasks.push(Task {
                    kind: Kind::Unexplained,
                    notes: vec![account.phenomenon],
                    on: vec![account.phenomenon],
                    why: format!("{} on it", counted(results, "statement", "statements")),
                    weight: results,
                });
            }
            continue;
        }
        for explanation in &account.explanations {
            let kind = match explanation.standing {
                Standing::Contested => Kind::Contested,
                Standing::Untested => Kind::Untested,
                _ => continue,
            };
            let mut about = vec![explanation.note];
            about.extend(&explanation.supported_by);
            about.extend(&explanation.contradicted_by);
            tasks.push(Task {
                kind,
                notes: about,
                on: vec![account.phenomenon],
                why: match kind {
                    Kind::Contested => format!(
                        "{} for it and {} against it",
                        explanation.supported_by.len(),
                        explanation.contradicted_by.len()
                    ),
                    _ => format!(
                        "one of {} of this phenomenon",
                        counted(account.explanations.len(), "explanation", "explanations")
                    ),
                },
                weight: results,
            });
        }
    }
    for (i, note) in notes.iter().enumerate() {
        if note.kind == NoteType::OpenProblem {
            let mut on: BTreeSet<usize> = an.embeds[i].iter().copied().collect();
            on.extend(an.incoming(i, "about"));
            if !on.iter().any(|&s| notes[s].kind == NoteType::Conjecture) {
                let known = topics.iter().find(|topic| topic.note == i).map_or(0, |topic| topic.claims.len());
                tasks.push(Task {
                    kind: Kind::Unstated,
                    notes: vec![i],
                    on: vec![i],
                    why: format!("{} on it", counted(known, "statement", "statements")),
                    weight: known,
                });
            }
        }
        if note.kind == NoteType::Result && note.is_original() && note.review.as_deref() == Some("draft") {
            let mut resting: Vec<usize> = ["assumes", "uses", "proof-uses", "generalizes"]
                .iter()
                .flat_map(|key| an.incoming(i, key))
                .chain(an.outgoing(i, "implies"))
                .chain(an.outgoing(i, "supports"))
                .chain(an.outgoing(i, "contradicts"))
                .collect();
            resting.sort_unstable();
            resting.dedup();
            if !resting.is_empty() {
                tasks.push(Task {
                    kind: Kind::Unchecked,
                    notes: vec![i],
                    on: known::articles_of(vault, an, i),
                    why: format!("{} on it", counted(resting.len(), "statement rests", "statements rest")),
                    weight: resting.len(),
                });
            }
        }
    }
    tasks.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then_with(|| b.weight.cmp(&a.weight))
            .then_with(|| notes[a.notes[0]].title.to_lowercase().cmp(&notes[b.notes[0]].title.to_lowercase()))
            .then_with(|| a.notes.cmp(&b.notes))
    });
    tasks
}

/// The tasks that are on an article or about a statement.
pub fn about(tasks: Vec<Task>, note: usize) -> Vec<Task> {
    tasks
        .into_iter()
        .filter(|task| task.on.contains(&note) || task.notes.contains(&note))
        .collect()
}

pub fn json(vault: &Vault, tasks: &[Task]) -> Value {
    let names = |list: &[usize]| list.iter().map(|&n| vault.notes[n].name.as_str()).collect::<Vec<_>>();
    Value::Array(
        tasks
            .iter()
            .map(|task| {
                json!({
                    "kind": task.kind.key(),
                    "notes": names(&task.notes),
                    "on": names(&task.on),
                    "why": task.why,
                    "how": task.kind.how(),
                })
            })
            .collect(),
    )
}

/// The tasks as text, with at most `limit` of each kind.
pub fn text(vault: &Vault, tasks: &[Task], limit: usize) -> String {
    let mut out = String::new();
    for kind in Kind::ALL {
        let of_kind: Vec<&Task> = tasks.iter().filter(|task| task.kind == kind).collect();
        if of_kind.is_empty() {
            continue;
        }
        out.push_str(&format!("{} ({})\n  {}\n", kind.heading(), of_kind.len(), kind.how()));
        for task in of_kind.iter().take(limit) {
            let first = &vault.notes[task.notes[0]];
            out.push_str(&format!("  - {}: {}\n", first.name, task.why));
            if kind == Kind::Opposed {
                out.push_str(&format!("      and {}\n", vault.notes[task.notes[1]].name));
            }
        }
        if of_kind.len() > limit {
            out.push_str(&format!("    and {} more (--limit)\n", of_kind.len() - limit));
        }
        out.push('\n');
    }
    out
}
