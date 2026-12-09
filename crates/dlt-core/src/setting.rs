//! The setting of a statement: the conditions it holds under, each on the part of the setup
//! that it restricts.
//!
//! A condition is a note with an `axis`: an assumption, or a definition of something a setup
//! is built from. A statement names its conditions in `assumes`, or links to an assumption in
//! its text. A condition may name further conditions in the same way, and an assumption
//! without an `axis` is a named set of them, so the conditions of a statement are everything
//! that `assumes` leads to.

use std::collections::BTreeSet;

use crate::analyze::Relation;
use crate::model::{Axis, NoteType, link_prop};
use crate::vault::Vault;

/// A note that a statement holds under.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Held {
    pub note: usize,
    /// The note through which the statement holds under it, where the statement does not name
    /// it itself: a named set of conditions, or a condition that is stated within another.
    pub through: Option<usize>,
}

/// Everything that `assumes` leads to from a statement, nearest first: its conditions, and
/// the named sets of conditions on the way to them.
pub fn held(relations: &[Relation], statement: usize) -> Vec<Held> {
    let assumes = link_prop("assumes");
    let mut out: Vec<Held> = Vec::new();
    let mut seen: BTreeSet<usize> = BTreeSet::from([statement]);
    let mut queue: Vec<(usize, Option<usize>)> = vec![(statement, None)];
    let mut at = 0;
    while at < queue.len() {
        let (from, _) = queue[at];
        at += 1;
        for r in relations.iter().filter(|r| r.from == from && r.prop == assumes) {
            if seen.insert(r.to) {
                let through = (from != statement).then_some(from);
                out.push(Held { note: r.to, through });
                queue.push((r.to, through));
            }
        }
    }
    out
}

/// The conditions among `held` that restrict one part of the setup.
pub fn on_axis(vault: &Vault, held: &[Held], axis: Axis) -> Vec<Held> {
    held.iter().filter(|h| vault.notes[h.note].axes.contains(&axis)).copied().collect()
}

/// Whether a note is a named set of conditions: an assumption that restricts nothing itself
/// and names at least two notes in `assumes`.
pub fn is_named_setting(vault: &Vault, relations: &[Relation], note: usize) -> bool {
    let assumes = link_prop("assumes");
    vault.notes[note].kind == NoteType::Assumption
        && vault.notes[note].axes.is_empty()
        && relations.iter().filter(|r| r.from == note && r.prop == assumes).count() >= 2
}
