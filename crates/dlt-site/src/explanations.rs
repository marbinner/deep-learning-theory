//! Why a phenomenon occurs, set against what has been found. An explanation is a statement
//! that names the phenomenon in `explains`, most often a conjecture, and a result that bears on
//! it names it in `supports` or `contradicts`. Put together for one phenomenon, that is a table
//! with a row for each explanation, and an explanation with nothing beside it is one that nobody
//! has tested as far as the wiki can tell. The section "Explanations and the evidence" on the
//! page of a phenomenon, its pack and the command `explanations` show the same.

use dlt_core::analyze::Analysis;
use dlt_core::model::NoteType;
use dlt_core::vault::Vault;
use serde_json::{Value, json};

use crate::known::{How, Topic};

/// Where an explanation stands, by the results that bear on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// A result implies it.
    Proved,
    /// A result refutes it.
    Refuted,
    /// It is a result itself: what it says is shown in its own setting.
    Shown,
    /// Evidence for it and against it.
    Contested,
    Supported,
    Contradicted,
    /// No result names it in `supports` or `contradicts`.
    Untested,
}

impl Standing {
    /// The word for it, on the page and in data.
    pub fn key(self) -> &'static str {
        match self {
            Standing::Proved => "proved",
            Standing::Refuted => "refuted",
            Standing::Shown => "shown in its setting",
            Standing::Contested => "contested",
            Standing::Supported => "supported",
            Standing::Contradicted => "contradicted",
            Standing::Untested => "untested",
        }
    }
}

/// One explanation of a phenomenon, with the statements that name it as evidence.
pub struct Explanation {
    pub note: usize,
    pub supported_by: Vec<usize>,
    pub contradicted_by: Vec<usize>,
    pub standing: Standing,
}

/// A phenomenon with its explanations.
pub struct Account {
    pub phenomenon: usize,
    /// By title.
    pub explanations: Vec<Explanation>,
    /// The results of the literature on the phenomenon that bear on none of the explanations,
    /// by title.
    pub silent: Vec<usize>,
}

/// The statements that speak for a statement and those that speak against it, by title.
/// `contradicts` holds in both directions, whichever of the two notes says so.
pub fn evidence(vault: &Vault, an: &Analysis, statement: usize) -> (Vec<usize>, Vec<usize>) {
    let by_title = |mut notes: Vec<usize>| {
        notes.sort_by_key(|&note| (vault.notes[note].title.to_lowercase(), note));
        notes.dedup();
        notes
    };
    let mut against = an.incoming(statement, "contradicts");
    against.extend(an.outgoing(statement, "contradicts"));
    (by_title(an.incoming(statement, "supports")), by_title(against))
}

fn explanation(vault: &Vault, an: &Analysis, note: usize) -> Explanation {
    let (supported_by, contradicted_by) = evidence(vault, an, note);
    let standing = match (vault.notes[note].kind, vault.notes[note].status.as_deref()) {
        (NoteType::Conjecture, Some("proved")) => Standing::Proved,
        (NoteType::Conjecture, Some("refuted")) => Standing::Refuted,
        _ if !supported_by.is_empty() && !contradicted_by.is_empty() => Standing::Contested,
        _ if !contradicted_by.is_empty() => Standing::Contradicted,
        _ if !supported_by.is_empty() => Standing::Supported,
        (NoteType::Result, _) => Standing::Shown,
        _ => Standing::Untested,
    };
    Explanation {
        note,
        supported_by,
        contradicted_by,
        standing,
    }
}

/// A phenomenon with its explanations, which may be none.
pub fn account(vault: &Vault, an: &Analysis, topics: &[Topic], phenomenon: usize) -> Account {
    let mut explaining = an.incoming(phenomenon, "explains");
    explaining.retain(|&note| matches!(vault.notes[note].kind, NoteType::Result | NoteType::Conjecture));
    explaining.sort_by_key(|&note| (vault.notes[note].title.to_lowercase(), note));
    explaining.dedup();
    let explanations: Vec<Explanation> = explaining.into_iter().map(|note| explanation(vault, an, note)).collect();
    let bears = |note: usize| {
        explanations
            .iter()
            .any(|e| e.note == note || e.supported_by.contains(&note) || e.contradicted_by.contains(&note))
    };
    let silent = topics
        .iter()
        .find(|topic| topic.note == phenomenon)
        .map(|topic| {
            topic
                .claims
                .iter()
                .filter(|claim| claim.how != How::Conjectured && !bears(claim.note))
                .map(|claim| claim.note)
                .collect()
        })
        .unwrap_or_default();
    Account {
        phenomenon,
        explanations,
        silent,
    }
}

/// Every phenomenon with its explanations, by title.
pub fn accounts(vault: &Vault, an: &Analysis, topics: &[Topic]) -> Vec<Account> {
    let mut phenomena: Vec<usize> = (0..vault.notes.len())
        .filter(|&i| vault.notes[i].kind == NoteType::Phenomenon)
        .collect();
    phenomena.sort_by_key(|&i| vault.notes[i].title.to_lowercase());
    phenomena.into_iter().map(|i| account(vault, an, topics, i)).collect()
}

impl Account {
    /// How many explanations stand in this way.
    pub fn standing(&self, standing: Standing) -> usize {
        self.explanations.iter().filter(|e| e.standing == standing).count()
    }

    pub fn json(&self, vault: &Vault) -> Value {
        let notes = &vault.notes;
        let names = |list: &[usize]| list.iter().map(|&n| notes[n].name.as_str()).collect::<Vec<_>>();
        json!({
            "phenomenon": notes[self.phenomenon].name,
            "explanations": self.explanations.iter().map(|e| json!({
                "name": notes[e.note].name,
                "says": notes[e.note].summary,
                "type": notes[e.note].kind.key(),
                "source": crate::front::source(vault, e.note),
                "original": notes[e.note].is_original(),
                "standing": e.standing.key(),
                "supported_by": names(&e.supported_by),
                "contradicted_by": names(&e.contradicted_by),
            })).collect::<Vec<_>>(),
            "results_that_bear_on_none": names(&self.silent),
        })
    }

    /// The explanations as text, for the command `explanations`.
    pub fn text(&self, vault: &Vault) -> String {
        let notes = &vault.notes;
        let mut out = format!("{}\n", notes[self.phenomenon].title);
        if self.explanations.is_empty() {
            out.push_str("  no explanation is written as a statement that names the phenomenon in `explains`\n");
        }
        for e in &self.explanations {
            out.push_str(&format!(
                "  {} [{}] {}\n",
                notes[e.note].name,
                crate::front::source(vault, e.note),
                e.standing.key()
            ));
            for (words, list) in [("supported by", &e.supported_by), ("contradicted by", &e.contradicted_by)] {
                for &note in list {
                    let how = How::of(&notes[note]).map_or(notes[note].kind.key(), How::key);
                    out.push_str(&format!("      {words}: {} ({how})\n", notes[note].name));
                }
            }
        }
        if !self.explanations.is_empty() && !self.silent.is_empty() {
            out.push_str(&format!("  results on it that bear on none of these: {}\n", self.silent.len()));
            for &note in &self.silent {
                out.push_str(&format!("      {}\n", notes[note].name));
            }
        }
        out
    }

    /// The table of the explanations in Markdown, for the pack of the phenomenon.
    pub fn markdown(&self, vault: &Vault) -> String {
        let links = |list: &[usize]| {
            let names: Vec<String> = list.iter().map(|&n| format!("[[{}]]", vault.notes[n].name)).collect();
            names.join("; ")
        };
        let mut out = String::from("| Explanation | Standing | Supported by | Contradicted by |\n|---|---|---|---|\n");
        for e in &self.explanations {
            out.push_str(&format!(
                "| [[{}]] | {} | {} | {} |\n",
                vault.notes[e.note].name,
                e.standing.key(),
                links(&e.supported_by),
                links(&e.contradicted_by)
            ));
        }
        out
    }
}

/// Every account as data, with the phenomena that have no explanation among them.
pub fn json_of(vault: &Vault, accounts: &[Account]) -> Value {
    Value::Array(accounts.iter().map(|account| account.json(vault)).collect())
}
