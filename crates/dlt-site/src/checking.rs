//! What has been checked and what waits for it: every statement with how far it has been
//! checked, who wrote it and how many pages show it. The page "Checking" and the command
//! `unchecked` list the same, in the same order.

use dlt_core::analyze::Analysis;
use dlt_core::model::contributor;
use dlt_core::vault::Vault;

use crate::history::History;

/// A statement and what a checker wants to know of it before opening it.
pub struct Entry {
    pub note: usize,
    /// The paper it comes from, if it names one.
    pub source: Option<usize>,
    /// Whether it keeps the words of its source.
    pub quoted: bool,
    /// How many articles show it.
    pub shown_on: usize,
    /// How many notes link to it.
    pub linked: usize,
    /// Who wrote it, the first writer first, as far as the history of the repository says.
    pub writers: Vec<String>,
}

impl Entry {
    /// Whether this contributor is one of those who wrote the statement, and so cannot be the
    /// one who checks it.
    pub fn written_by(&self, name: &str) -> bool {
        self.writers.iter().any(|writer| contributor(writer) == contributor(name))
    }
}

/// Every statement of the vault. Those that the most pages show come first: a mistake in them
/// is read the most often.
pub fn statements(vault: &Vault, an: &Analysis, history: &History) -> Vec<Entry> {
    let mut entries: Vec<Entry> = vault
        .notes
        .iter()
        .enumerate()
        .filter(|(_, note)| note.kind.is_statement())
        .map(|(i, note)| Entry {
            note: i,
            source: note.linked("source").first().and_then(|link| vault.resolve(&link.target)),
            quoted: note.has_quote(),
            shown_on: an.embedded_in[i].len(),
            linked: an.backlinks[i].len(),
            writers: history.writers(&note.display_path),
        })
        .collect();
    entries.sort_by(|a, b| {
        (b.shown_on, b.linked).cmp(&(a.shown_on, a.linked)).then_with(|| {
            vault.notes[a.note]
                .title
                .to_lowercase()
                .cmp(&vault.notes[b.note].title.to_lowercase())
        })
    });
    entries
}

/// How far the checking of the wiki has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    pub statements: usize,
    /// Those that somebody other than their writer has checked.
    pub checked: usize,
    /// Those that keep the words of their source.
    pub quoted: usize,
}

pub fn count(vault: &Vault) -> Count {
    let statements = || vault.notes.iter().filter(|note| note.kind.is_statement());
    Count {
        statements: statements().count(),
        checked: statements().filter(|note| note.is_checked()).count(),
        quoted: statements().filter(|note| note.has_quote()).count(),
    }
}
