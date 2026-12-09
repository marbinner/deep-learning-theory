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
use crate::vault::{Vault, norm};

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

/// How a statement stands to one part of the setup.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Stand {
    /// It holds under these conditions. On the architecture there may be none, and then it
    /// names pages of architectures, which [`Setting::architectures`] holds.
    Under(Vec<Held>),
    /// It holds whatever is chosen there: the part is listed under `independent-of`.
    Any,
    /// Its source does not report what was chosen: the part is listed under `unreported`.
    Unreported,
    /// An experiment is run at the sizes it is run at: the regime of an observation that
    /// names no condition on it.
    AsRun,
    /// The note does not say.
    Unrecorded,
}

/// Where a statement holds: how it stands to each part of the setup.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Setting {
    /// The seven parts of the setup, in their order.
    pub parts: Vec<(Axis, Stand)>,
    /// What the statement assumes about the run itself.
    pub trajectory: Vec<Held>,
    /// The named sets of conditions that it holds under.
    pub named: Vec<Held>,
    /// The architectures it names, itself or through a condition, as they are written.
    pub architectures: Vec<String>,
    /// The model systems it names, itself or through a condition, as they are written.
    pub models: Vec<String>,
    /// How several conditions on one part read. Those of a theorem, a derivation or a
    /// conjecture hold together: the statement is about the setups that meet all of them.
    /// Those of an observation are the setups that were tried, each on its own.
    pub together: bool,
}

impl Setting {
    pub fn stand(&self, axis: Axis) -> &Stand {
        &self.parts.iter().find(|(part, _)| *part == axis).expect("a part of the setup").1
    }

    /// The parts of the setup about which the note says nothing.
    pub fn unrecorded(&self) -> Vec<Axis> {
        self.parts
            .iter()
            .filter(|(_, stand)| *stand == Stand::Unrecorded)
            .map(|(axis, _)| *axis)
            .collect()
    }

    /// Whether the note says nothing at all about where the statement holds.
    pub fn is_empty(&self) -> bool {
        self.parts
            .iter()
            .all(|(_, stand)| matches!(stand, Stand::Unrecorded | Stand::AsRun))
            && self.trajectory.is_empty()
            && self.models.is_empty()
    }
}

/// The pages that a statement names with a link property, itself or through what it holds
/// under, as they are written, each once.
fn pages(vault: &Vault, held: &[Held], statement: usize, key: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for note in std::iter::once(statement).chain(held.iter().map(|h| h.note)) {
        for link in vault.notes[note].linked(key) {
            if !out.iter().any(|other| norm(other) == norm(&link.target)) {
                out.push(link.target.clone());
            }
        }
    }
    out
}

/// Where a statement holds, part by part.
pub fn setting(vault: &Vault, relations: &[Relation], statement: usize) -> Setting {
    let note = &vault.notes[statement];
    let observed = note.rigor.as_deref() == Some("empirical");
    let all = held(relations, statement);
    let architectures = pages(vault, &all, statement, "architectures");
    let models = pages(vault, &all, statement, "models");
    let parts = Axis::SETUP
        .iter()
        .map(|&axis| {
            let under = on_axis(vault, &all, axis);
            let stand = if !under.is_empty() || (axis == Axis::Architecture && !architectures.is_empty()) {
                Stand::Under(under)
            } else if note.independent_of.contains(&axis) {
                Stand::Any
            } else if note.unreported.contains(&axis) {
                Stand::Unreported
            } else if axis == Axis::Regime && observed {
                Stand::AsRun
            } else {
                Stand::Unrecorded
            };
            (axis, stand)
        })
        .collect();
    Setting {
        parts,
        trajectory: on_axis(vault, &all, Axis::Trajectory),
        named: all.iter().filter(|h| is_named_setting(vault, relations, h.note)).copied().collect(),
        architectures,
        models,
        together: !observed,
    }
}

/// Whether every setup that meets the condition `strong` meets the condition `weak`: the two
/// are one note, or `implies` leads from the one to the other.
pub fn entails(relations: &[Relation], strong: usize, weak: usize) -> bool {
    let implies = link_prop("implies");
    let mut seen: BTreeSet<usize> = BTreeSet::from([strong]);
    let mut queue = vec![strong];
    while let Some(next) = queue.pop() {
        if next == weak {
            return true;
        }
        for r in relations.iter().filter(|r| r.from == next && r.prop == implies) {
            if seen.insert(r.to) {
                queue.push(r.to);
            }
        }
    }
    false
}

/// How the settings of two statements stand to each other on one part of the setup.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Compared {
    /// The same setups: the same conditions, or conditions that imply each other, or
    /// neither statement depends on the part.
    Same,
    /// Every setup of the first is one of the second: the second covers the first.
    FirstWithin,
    /// Every setup of the second is one of the first.
    SecondWithin,
    /// Different conditions, of which the wiki records no order.
    Differ,
    /// One of the two notes does not say, or its source does not.
    Unknown,
}

impl Compared {
    pub fn key(self) -> &'static str {
        match self {
            Compared::Same => "same",
            Compared::FirstWithin => "first-within",
            Compared::SecondWithin => "second-within",
            Compared::Differ => "differ",
            Compared::Unknown => "unknown",
        }
    }
}

/// Whether the setups that `narrow` allows on one part are all setups that `wide` allows, as
/// far as the wiki records. Both hold under conditions there.
///
/// The conditions of a statement stand for a set of setups: all that meet every condition
/// where they hold together, and all that meet one of them where each was tried. The pages of
/// architectures that a statement names are always read as each of them.
fn within(relations: &[Relation], axis: Axis, narrow: &Setting, wide: &Setting) -> bool {
    let (Stand::Under(from), Stand::Under(to)) = (narrow.stand(axis), wide.stand(axis)) else {
        return false;
    };
    let follows = |n: &Held, w: &Held| entails(relations, n.note, w.note);
    let conditions = to.is_empty()
        || (!from.is_empty()
            && match (narrow.together, wide.together) {
                (true, true) => to.iter().all(|w| from.iter().any(|n| follows(n, w))),
                (false, true) => from.iter().all(|n| to.iter().all(|w| follows(n, w))),
                (true, false) => from.iter().any(|n| to.iter().any(|w| follows(n, w))),
                (false, false) => from.iter().all(|n| to.iter().any(|w| follows(n, w))),
            });
    let pages = axis != Axis::Architecture
        || wide.architectures.is_empty()
        || (!narrow.architectures.is_empty()
            && narrow
                .architectures
                .iter()
                .all(|page| wide.architectures.iter().any(|other| norm(other) == norm(page))));
    conditions && pages
}

/// Compare two settings on one part of the setup.
pub fn compare(relations: &[Relation], axis: Axis, first: &Setting, second: &Setting) -> Compared {
    match (first.stand(axis), second.stand(axis)) {
        (Stand::Unrecorded | Stand::Unreported, _) | (_, Stand::Unrecorded | Stand::Unreported) => Compared::Unknown,
        (Stand::Any, Stand::Any) => Compared::Same,
        (Stand::Any, _) => Compared::SecondWithin,
        (_, Stand::Any) => Compared::FirstWithin,
        // Two experiments, each at its own sizes.
        (Stand::AsRun, Stand::AsRun) => Compared::Unknown,
        // An experiment that meets a condition on the regime names it. One that names none
        // stands beside a statement about a regime as a run at some sizes beside a limit.
        (Stand::AsRun, Stand::Under(_)) | (Stand::Under(_), Stand::AsRun) => Compared::Differ,
        (Stand::Under(_), Stand::Under(_)) => match (within(relations, axis, first, second), within(relations, axis, second, first)) {
            (true, true) => Compared::Same,
            (true, false) => Compared::FirstWithin,
            (false, true) => Compared::SecondWithin,
            (false, false) => Compared::Differ,
        },
    }
}
