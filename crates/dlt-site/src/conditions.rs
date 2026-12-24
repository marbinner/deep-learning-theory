//! Where statements hold. A result or a conjecture holds under conditions, and each condition
//! restricts one part of the setup: the data, the target, the architecture, the
//! initialization, the objective, the algorithm or the regime. This module puts that together
//! in five ways: the setting of one statement part by part, for its page, its pack and the
//! command `compare`; two statements side by side, for the same command; everything that
//! holds under one condition, for the page of the condition; the conditions on one part of
//! the setup in their order, for the pages "Conditions" and the command `conditions`; and the
//! statements on one subject by the part of the setup, for its article and the command `known`.

use std::collections::{BTreeMap, BTreeSet};

use dlt_core::analyze::Analysis;
use dlt_core::model::{Axis, NoteType, link_prop};
use dlt_core::setting::{self, Compared, Held, Setting, Stand};
use dlt_core::vault::{Note, Vault, slugify};
use maud::{Markup, html};
use serde_json::{Value, json};

use crate::known::{How, Topic};
use crate::page::{Ctx, Page, layout};

/// Whether a note says where it holds: a result or a conjecture.
pub fn has_setting(note: &Note) -> bool {
    matches!(note.kind, NoteType::Result | NoteType::Conjecture)
}

/// The address of the page of one part of the setup, from the root of the site.
pub fn axis_path(axis: Axis) -> String {
    format!("conditions/{}/", axis.key())
}

/// The title of the page of one part of the setup.
pub fn axis_title(axis: Axis) -> String {
    match axis {
        Axis::Trajectory => "Assumptions about the run".to_string(),
        _ => format!("Conditions on the {}", axis.key()),
    }
}

/// What the page of one part of the setup holds, in a sentence.
pub fn axis_about(axis: Axis) -> String {
    match axis {
        Axis::Trajectory => {
            "What statements assume about the run itself, which no choice of the setup guarantees, and the statements that are conditional on it.".to_string()
        }
        _ => format!(
            "The conditions that fix {}, the weaker above the stronger, each with the statements that hold under it.",
            axis.fixes()
        ),
    }
}

/// What a statement says about one part of the setup where it names no condition, in words.
/// `None` where it holds under conditions.
pub fn stand_words(stand: &Stand) -> Option<&'static str> {
    match stand {
        Stand::Under(_) => None,
        Stand::Any => Some("any: the statement does not depend on it"),
        Stand::Unreported => Some("not reported by the source"),
        Stand::AsRun => Some("the sizes at which the experiment was run"),
        Stand::Unrecorded => Some("not recorded"),
    }
}

/// How two settings stand to each other on one part, in words.
pub fn compared_words(compared: Compared) -> &'static str {
    match compared {
        Compared::Same => "the same",
        Compared::FirstWithin => "the first is within the second",
        Compared::SecondWithin => "the second is within the first",
        Compared::Differ => "differ",
        Compared::Unknown => "not known",
    }
}

/// A page that a statement names, by its title where the page is written.
fn page_name(vault: &Vault, page: &str) -> String {
    vault
        .resolve(page)
        .map_or_else(|| page.to_string(), |i| vault.notes[i].title.clone())
}

/// The names of what a statement holds under on one part: its conditions, and on the
/// architecture the pages of architectures that it names.
fn names_on(vault: &Vault, setting: &Setting, axis: Axis) -> Vec<String> {
    let mut names = Vec::new();
    if let Stand::Under(held) = setting.stand(axis) {
        names.extend(held.iter().map(|h| vault.notes[h.note].title.clone()));
        if axis == Axis::Architecture {
            names.extend(setting.architectures.iter().map(|page| page_name(vault, page)));
        }
    }
    names
}

/// One part of a setting on a line of text.
fn part_text(vault: &Vault, setting: &Setting, axis: Axis) -> String {
    match stand_words(setting.stand(axis)) {
        Some(words) => words.to_string(),
        None => names_on(vault, setting, axis).join("; "),
    }
}

/// A statement on a line of text: its name, what it is, and where it is from.
fn statement_text(vault: &Vault, i: usize) -> String {
    let note = &vault.notes[i];
    let paper = note.linked("source").first().and_then(|link| vault.resolve(&link.target));
    let from = match (paper, &note.locator, &note.author) {
        (Some(paper), Some(locator), _) => format!(" ({}, {locator})", vault.notes[paper].name),
        (Some(paper), None, _) => format!(" ({})", vault.notes[paper].name),
        (None, _, Some(author)) => format!(" (original work by {author})"),
        _ => String::new(),
    };
    format!("{}: {}{from}", note.title, note.statement_label().to_lowercase())
}

/// The setting of one statement as text, a line for each part of the setup.
pub fn setting_text(vault: &Vault, an: &Analysis, i: usize) -> String {
    let found = setting::setting(vault, &an.relations, i);
    let mut out = format!("{}\n", statement_text(vault, i));
    for axis in Axis::SETUP {
        out.push_str(&format!("  {:<16}{}\n", axis.key(), part_text(vault, &found, axis)));
    }
    if !found.trajectory.is_empty() {
        let names: Vec<_> = found.trajectory.iter().map(|h| vault.notes[h.note].title.clone()).collect();
        out.push_str(&format!("  {:<16}{}\n", "about the run", names.join("; ")));
    }
    if !found.models.is_empty() {
        let names: Vec<_> = found.models.iter().map(|page| page_name(vault, page)).collect();
        out.push_str(&format!("  {:<16}{}\n", "model system", names.join("; ")));
    }
    if matches!(vault.notes[i].kind, NoteType::Result | NoteType::Conjecture) {
        out.push_str(if found.together {
            "Several conditions on one part hold together: the statement is about the setups that meet all of them.\n"
        } else {
            "Several conditions on one part are the setups that were tried, each on its own.\n"
        });
    }
    let unrecorded = found.unrecorded();
    if !unrecorded.is_empty() {
        out.push_str(&format!(
            "The note does not record: {}. That is a gap in the note and no claim.\n",
            Axis::keys(&unrecorded)
        ));
    }
    out
}

/// The setting of one statement as data.
pub fn setting_json(vault: &Vault, an: &Analysis, i: usize) -> Value {
    let found = setting::setting(vault, &an.relations, i);
    let note = &vault.notes[i];
    let held = |h: &Held| {
        json!({
            "name": vault.notes[h.note].name,
            "type": vault.notes[h.note].kind.key(),
            "through": h.through.map(|via| vault.notes[via].name.clone()),
        })
    };
    let parts: serde_json::Map<String, Value> = Axis::SETUP
        .iter()
        .map(|&axis| {
            let stand = found.stand(axis);
            let (key, conditions) = match stand {
                Stand::Under(under) => ("conditions", under.iter().map(held).collect()),
                Stand::Any => ("any", Vec::new()),
                Stand::Unreported => ("unreported", Vec::new()),
                Stand::AsRun => ("as-run", Vec::new()),
                Stand::Unrecorded => ("unrecorded", Vec::new()),
            };
            let mut part = json!({ "stand": key, "conditions": conditions });
            if axis == Axis::Architecture {
                part["architectures"] = json!(found.architectures);
            }
            (axis.key().to_string(), part)
        })
        .collect();
    json!({
        "name": note.name,
        "type": note.kind.key(),
        "how": How::of(note).map(How::key),
        "conditions_read": if found.together { "together" } else { "each" },
        "parts": parts,
        "trajectory": found.trajectory.iter().map(held).collect::<Vec<_>>(),
        "named_sets": found.named.iter().map(held).collect::<Vec<_>>(),
        "models": found.models,
    })
}

/// Two statements side by side, part by part, as text.
pub fn compare_text(vault: &Vault, an: &Analysis, first: usize, second: usize) -> String {
    let (a, b) = (
        setting::setting(vault, &an.relations, first),
        setting::setting(vault, &an.relations, second),
    );
    let mut out = format!(
        "first:  {}\nsecond: {}\n\n",
        statement_text(vault, first),
        statement_text(vault, second)
    );
    let mut by: Vec<(Compared, Vec<Axis>)> = Vec::new();
    for axis in Axis::SETUP {
        let compared = setting::compare(&an.relations, axis, &a, &b);
        out.push_str(&format!(
            "{}\n  first:  {}\n  second: {}\n  {}\n",
            axis.key(),
            part_text(vault, &a, axis),
            part_text(vault, &b, axis),
            compared_words(compared)
        ));
        match by.iter_mut().find(|(other, _)| *other == compared) {
            Some((_, axes)) => axes.push(axis),
            None => by.push((compared, vec![axis])),
        }
    }
    for (which, found) in [("first", &a), ("second", &b)] {
        if !found.trajectory.is_empty() {
            let names: Vec<_> = found.trajectory.iter().map(|h| vault.notes[h.note].title.clone()).collect();
            out.push_str(&format!("The {which} also assumes about the run itself: {}\n", names.join("; ")));
        }
    }
    out.push('\n');
    for (compared, lead, tail) in [
        (Compared::Same, "The same on", ""),
        (
            Compared::FirstWithin,
            "The first is within the second on",
            " (every setup of the first there is one of the second)",
        ),
        (
            Compared::SecondWithin,
            "The second is within the first on",
            " (every setup of the second there is one of the first)",
        ),
        (
            Compared::Differ,
            "They differ on",
            " (different conditions, of which the wiki records no order)",
        ),
        (
            Compared::Unknown,
            "Not known on",
            " (a note does not record the part, or its source does not report it)",
        ),
    ] {
        if let Some((_, axes)) = by.iter().find(|(other, _)| *other == compared) {
            out.push_str(&format!("{lead}: {}{tail}.\n", Axis::keys(axes)));
        }
    }
    out
}

/// Two statements side by side, part by part, as data.
pub fn compare_json(vault: &Vault, an: &Analysis, first: usize, second: usize) -> Value {
    let (a, b) = (
        setting::setting(vault, &an.relations, first),
        setting::setting(vault, &an.relations, second),
    );
    let parts: serde_json::Map<String, Value> = Axis::SETUP
        .iter()
        .map(|&axis| (axis.key().to_string(), json!(setting::compare(&an.relations, axis, &a, &b).key())))
        .collect();
    json!({
        "first": setting_json(vault, an, first),
        "second": setting_json(vault, an, second),
        "compared": parts,
    })
}

/// The setting of one statement as a Markdown table, for its pack.
pub fn setting_markdown(vault: &Vault, an: &Analysis, i: usize) -> String {
    let found = setting::setting(vault, &an.relations, i);
    let mut out = String::from("| Part of the setup | Where the statement holds |\n|---|---|\n");
    let linked = |names: Vec<String>| names.iter().map(|name| format!("[[{name}]]")).collect::<Vec<_>>().join(", ");
    for axis in Axis::SETUP {
        let cell = match stand_words(found.stand(axis)) {
            Some(words) => words.to_string(),
            None => linked(names_on(vault, &found, axis)),
        };
        out.push_str(&format!("| {} | {cell} |\n", axis.key()));
    }
    if !found.trajectory.is_empty() {
        let names = found.trajectory.iter().map(|h| vault.notes[h.note].title.clone()).collect();
        out.push_str(&format!("| about the run itself | {} |\n", linked(names)));
    }
    if !found.models.is_empty() {
        let names = found.models.iter().map(|page| page_name(vault, page)).collect();
        out.push_str(&format!("| model system | {} |\n", linked(names)));
    }
    out
}

/// A statement that holds under a condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Under {
    pub statement: usize,
    /// The note through which it holds under the condition, where it does not name it itself.
    pub through: Option<usize>,
}

/// Every result and conjecture of the wiki with what it holds under, read once for a page.
pub struct Statements {
    /// The results and the conjectures, in the order of their titles.
    pub notes: Vec<usize>,
    held: Vec<Vec<Held>>,
    settings: Vec<Setting>,
}

impl Statements {
    pub fn new(vault: &Vault, an: &Analysis) -> Statements {
        let mut notes: Vec<usize> = (0..vault.notes.len()).filter(|&i| has_setting(&vault.notes[i])).collect();
        notes.sort_by_key(|&i| vault.notes[i].title.to_lowercase());
        let held = notes.iter().map(|&i| setting::held(&an.relations, i)).collect();
        let settings = notes.iter().map(|&i| setting::setting(vault, &an.relations, i)).collect();
        Statements { notes, held, settings }
    }

    /// The statements that hold under a note: a condition, or a named set of conditions.
    pub fn under(&self, condition: usize) -> Vec<Under> {
        self.notes
            .iter()
            .zip(&self.held)
            .filter_map(|(&statement, held)| {
                held.iter().find(|h| h.note == condition).map(|h| Under {
                    statement,
                    through: h.through,
                })
            })
            .collect()
    }

    /// The statements that stand to one part of the setup in one way.
    pub fn standing(&self, axis: Axis, wanted: &Stand) -> Vec<usize> {
        self.notes
            .iter()
            .zip(&self.settings)
            .filter(|(_, found)| axis.is_setup() && found.stand(axis) == wanted)
            .map(|(&statement, _)| statement)
            .collect()
    }

    /// The statements that hold under some condition on one part of the setup.
    pub fn conditioned(&self, axis: Axis) -> Vec<usize> {
        self.notes
            .iter()
            .zip(&self.settings)
            .filter(|(_, found)| match axis {
                Axis::Trajectory => !found.trajectory.is_empty(),
                _ => matches!(found.stand(axis), Stand::Under(_)),
            })
            .map(|(&statement, _)| statement)
            .collect()
    }

    /// Each statement with the parts of the setup that its note does not record, for those
    /// that leave one out.
    pub fn unrecorded(&self) -> Vec<(usize, Vec<Axis>)> {
        self.notes
            .iter()
            .zip(&self.settings)
            .map(|(&statement, found)| (statement, found.unrecorded()))
            .filter(|(_, axes)| !axes.is_empty())
            .collect()
    }
}

/// The conditions on one part of the setup, in the order of their titles.
pub fn conditions(vault: &Vault, axis: Axis) -> Vec<usize> {
    let mut found: Vec<usize> = (0..vault.notes.len()).filter(|&i| vault.notes[i].axes.contains(&axis)).collect();
    found.sort_by_key(|&i| vault.notes[i].title.to_lowercase());
    found
}

/// The named sets of conditions, in the order of their titles.
pub fn named_sets(vault: &Vault, an: &Analysis) -> Vec<usize> {
    let mut found: Vec<usize> = (0..vault.notes.len())
        .filter(|&i| setting::is_named_setting(vault, &an.relations, i))
        .collect();
    found.sort_by_key(|&i| vault.notes[i].title.to_lowercase());
    found
}

/// A condition in the order of one part of the setup, with the conditions that imply it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub note: usize,
    pub stronger: Vec<Node>,
}

/// The conditions on one part of the setup as trees: at the roots those that imply no other
/// condition on the part, and under each the conditions that imply it. A condition that
/// implies two others stands under both.
pub fn tree(vault: &Vault, an: &Analysis, axis: Axis) -> Vec<Node> {
    let all = conditions(vault, axis);
    // Where each condition stands among those on the part: the conditions under one stand in
    // that order.
    let place: BTreeMap<usize, usize> = all.iter().enumerate().map(|(at, &c)| (c, at)).collect();
    let implies = link_prop("implies");
    // The relations are read once, for the conditions that have a weaker one on the part and
    // for the stronger ones on the part under each: there are many times more relations than
    // conditions, and most of them say something else.
    let mut has_weaker: BTreeSet<usize> = BTreeSet::new();
    let mut above: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for r in &an.relations {
        if r.prop == implies && place.contains_key(&r.from) && place.contains_key(&r.to) {
            has_weaker.insert(r.from);
            above.entry(r.to).or_default().push(r.from);
        }
    }
    for stronger in above.values_mut() {
        stronger.sort_by_key(|c| place[c]);
        stronger.dedup();
    }
    fn grow(note: usize, above: &BTreeMap<usize, Vec<usize>>, path: &mut BTreeSet<usize>) -> Node {
        path.insert(note);
        let next: Vec<usize> = above
            .get(&note)
            .into_iter()
            .flatten()
            .copied()
            .filter(|c| !path.contains(c))
            .collect();
        let stronger = next.into_iter().map(|c| grow(c, above, path)).collect();
        path.remove(&note);
        Node { note, stronger }
    }
    all.iter()
        .filter(|c| !has_weaker.contains(c))
        .map(|&c| grow(c, &above, &mut BTreeSet::new()))
        .collect()
}

// ---- Pages ----------------------------------------------------------------------------------

/// The conditions of one row of a statement's table, as links.
fn held_links(ctx: &Ctx, held: &[Held]) -> Markup {
    html! {
        @for (k, h) in held.iter().enumerate() {
            @if k > 0 { ", " }
            (ctx.note_link(h.note))
            @if let Some(via) = h.through { " " span.setting-through { "(through " (ctx.note_link(via)) ")" } }
        }
    }
}

/// On the page of a result or a conjecture: where it holds, a row for each part of the setup.
pub fn setting_section(ctx: &Ctx, i: usize) -> Markup {
    let note = &ctx.vault.notes[i];
    if !has_setting(note) {
        return html! {};
    }
    let found = setting::setting(ctx.vault, &ctx.an.relations, i);
    let several = found
        .parts
        .iter()
        .any(|(_, stand)| matches!(stand, Stand::Under(held) if held.len() > 1));
    let unrecorded = found.unrecorded();
    html! {
        section.setting {
            h2 #setting { "Where this holds" }
            p.known-words {
                @if found.together {
                    "The conditions that the statement holds under, by the part of the setup that each restricts."
                    @if several { " Where a row names several, they hold together." }
                } @else {
                    "The setups in which this was observed, by the part of the setup."
                    @if several { " Where a row names several, each was tried." }
                }
                " " a href={ (ctx.prefix) "conditions/" } { "Every condition of the wiki" } "."
            }
            table.setting-table {
                tbody {
                    @for (axis, stand) in &found.parts {
                        tr.unrecorded[*stand == Stand::Unrecorded] {
                            th scope="row" { a href={ (ctx.prefix) (axis_path(*axis)) } title=(axis.fixes()) { (axis.label()) } }
                            td {
                                @match stand {
                                    Stand::Under(held) => {
                                        (held_links(ctx, held))
                                        @if *axis == Axis::Architecture {
                                            @for (k, page) in found.architectures.iter().enumerate() {
                                                @if k > 0 || !held.is_empty() { ", " }
                                                (ctx.target_link(page))
                                            }
                                        }
                                    }
                                    Stand::Any => { strong { "Any." } " The statement does not depend on it." }
                                    Stand::Unreported => { "Not reported by the source." }
                                    Stand::AsRun => { "The sizes at which the experiment was run." }
                                    Stand::Unrecorded => { "Not recorded." }
                                }
                            }
                        }
                    }
                    @if !found.trajectory.is_empty() {
                        tr.about-the-run {
                            th scope="row" {
                                a href={ (ctx.prefix) (axis_path(Axis::Trajectory)) } title=(Axis::Trajectory.fixes()) { "About the run" }
                            }
                            td {
                                (held_links(ctx, &found.trajectory))
                                span.setting-note { " The statement is conditional on this: no choice of the setup guarantees it." }
                            }
                        }
                    }
                    @if !found.models.is_empty() {
                        tr {
                            th scope="row" { "Model system" }
                            td {
                                @for (k, page) in found.models.iter().enumerate() {
                                    @if k > 0 { ", " }
                                    (ctx.target_link(page))
                                }
                            }
                        }
                    }
                }
            }
            @if !unrecorded.is_empty() {
                p.known-words {
                    "\"Not recorded\" is a gap in this page and no claim: the page does not yet say what its source assumes there, or that the statement does not depend on it."
                }
            }
        }
    }
}

/// A statement in a list of what holds under a condition.
///
/// Without `gloss` the line leaves out the summary. The page of a part of the setup lists a
/// statement again under every condition that it names: there the name, which says what the
/// statement claims, is enough, and the summaries were half of the page.
fn under_entry(ctx: &Ctx, under: &Under, gloss: bool) -> Markup {
    let note = &ctx.vault.notes[under.statement];
    html! {
        li {
            span.kind-tag { (note.statement_label()) } " "
            (ctx.note_link(under.statement))
            @if let Some(via) = under.through { " " span.setting-through { "(through " (ctx.note_link(via)) ")" } }
            @if gloss { span.gloss { " — " (note.summary) } }
        }
    }
}

/// The statements under a condition, by how they are known. Original work is kept apart.
fn under_lists(ctx: &Ctx, under: &[Under]) -> Markup {
    let notes = &ctx.vault.notes;
    let published = |how: Option<How>| -> Vec<&Under> {
        under
            .iter()
            .filter(|u| !notes[u.statement].is_original() && How::of(&notes[u.statement]) == how)
            .collect()
    };
    let original: Vec<&Under> = under.iter().filter(|u| notes[u.statement].is_original()).collect();
    html! {
        @for how in How::ALL {
            @let here = published(Some(how));
            @if !here.is_empty() {
                h3 class={ "how how-" (how.key()) } { (how.heading()) }
                ul.page-list { @for u in here { (under_entry(ctx, u, true)) } }
            }
        }
        @let settled = published(None);
        @if !settled.is_empty() {
            h3 { "Settled conjectures" }
            ul.page-list { @for u in settled { (under_entry(ctx, u, true)) } }
        }
        @if !original.is_empty() {
            h3 { "Original research, not peer reviewed" }
            ul.page-list { @for u in original { (under_entry(ctx, u, true)) } }
        }
    }
}

/// On the page of a condition or of a named set of conditions: everything that holds under
/// it, itself or through another note.
pub fn condition_section(ctx: &Ctx, i: usize) -> Markup {
    let note = &ctx.vault.notes[i];
    let named = setting::is_named_setting(ctx.vault, &ctx.an.relations, i);
    if !note.is_condition() && !named {
        return html! {};
    }
    let under = ctx.statements().under(i);
    html! {
        section.setting {
            h2 #holds { "What holds under this" }
            @if under.is_empty() {
                p.known-words { "The wiki holds no result or conjecture that names this " @if named { "set of conditions" } @else { "condition" } "." }
            } @else {
                p.known-words {
                    "The results and conjectures that hold under this "
                    @if named { "set of conditions" } @else { "condition" }
                    ", by how they are known. One that names it through another note says which."
                    @if !named {
                        " "
                        @for (k, axis) in note.axes.iter().enumerate() {
                            @if k > 0 { ", " }
                            a href={ (ctx.prefix) (axis_path(*axis)) } { (axis_title(*axis)) }
                        }
                        "."
                    }
                }
                (under_lists(ctx, &under))
            }
        }
    }
}

/// How many statements a list holds by how they are known, as a line of numbers.
fn how_counts(ctx: &Ctx, statements: &[usize]) -> Markup {
    let notes = &ctx.vault.notes;
    html! {
        @for how in How::ALL {
            @let n = statements.iter().filter(|&&s| How::of(&notes[s]) == Some(how)).count();
            @if n > 0 { span class={ "how how-" (how.key()) } { (n) " " (how.key()) } " " }
        }
    }
}

/// One condition on the page of a part of the setup, with the conditions that imply it.
fn node(ctx: &Ctx, statements: &Statements, axis: Axis, node: &Node) -> Markup {
    let note = &ctx.vault.notes[node.note];
    let under = statements.under(node.note);
    let listed: Vec<usize> = under.iter().map(|u| u.statement).collect();
    let others: Vec<Axis> = note.axes.iter().copied().filter(|other| *other != axis).collect();
    html! {
        li {
            div.condition {
                (ctx.note_link(node.note))
                @if note.kind == NoteType::Definition { " " span.kind-tag { "definition" } }
                @if !others.is_empty() { " " span.kind-tag { "also on the " (Axis::keys(&others)) } }
                span.gloss { " — " (note.summary) }
            }
            @if !under.is_empty() {
                details.condition-holds {
                    summary { (crate::page::counted(under.len(), "statement", "statements")) ": " (how_counts(ctx, &listed)) }
                    ul.page-list { @for u in &under { (under_entry(ctx, u, false)) } }
                }
            }
            @if !node.stronger.is_empty() {
                ul.condition-tree { @for stronger in &node.stronger { (self::node(ctx, statements, axis, stronger)) } }
            }
        }
    }
}

/// A list of statements behind a line that says how many there are.
fn folded(ctx: &Ctx, lead: &str, statements: &[usize]) -> Markup {
    html! {
        details.condition-holds {
            summary { (lead) ": " (crate::page::counted(statements.len(), "statement", "statements")) }
            p { (ctx.note_list(statements)) }
        }
    }
}

/// The page of one part of the setup: its conditions in their order, each with what holds
/// under it, and the statements that name no condition on the part.
pub fn axis_page(ctx: &Ctx, axis: Axis) -> String {
    let statements = ctx.statements();
    let trees = tree(ctx.vault, ctx.an, axis);
    let (title, about, path) = (axis_title(axis), axis_about(axis), axis_path(axis));
    let any = statements.standing(axis, &Stand::Any);
    let unreported = statements.standing(axis, &Stand::Unreported);
    let as_run = statements.standing(axis, &Stand::AsRun);
    let unrecorded = statements.standing(axis, &Stand::Unrecorded);
    let main = html! {
        article {
            header.page-head {
                nav.crumbs { a href={ (ctx.prefix) "conditions/" } { "Conditions" } }
                h1.page-title { (title) }
                p.page-summary { (about) }
            }
            div.body {
                @if axis.is_setup() {
                    p {
                        "A condition on the " (axis.key()) " fixes " (axis.fixes()) ". "
                        "A condition that implies another stands under it: every setup that meets the one meets the other, "
                        "so what holds under the weaker condition covers the setups of the stronger one. "
                        "The order is what the notes record with " code { "implies" } "; two conditions side by side may still be related."
                    }
                } @else {
                    p {
                        "These are no conditions on a setup. Each is an assumption about the run itself: that the loss falls below a threshold at some time, "
                        "that the parameters stay bounded. Nobody chooses that, so a statement that holds under one is conditional on what training does."
                    }
                }
                @if trees.is_empty() {
                    p { "The wiki holds no such condition yet." }
                } @else {
                    ul.condition-tree.top { @for root in &trees { (node(ctx, statements, axis, root)) } }
                }
                @if axis.is_setup() {
                    h2 #without { "Statements that name no condition on the " (axis.key()) }
                    @if !any.is_empty() { (folded(ctx, "Hold whatever is chosen there", &any)) }
                    @if !unreported.is_empty() { (folded(ctx, "The source does not report it", &unreported)) }
                    @if !as_run.is_empty() { (folded(ctx, "Observed at the sizes of the experiment", &as_run)) }
                    @if !unrecorded.is_empty() { (folded(ctx, "The page does not record it yet", &unrecorded)) }
                    @if any.is_empty() && unreported.is_empty() && as_run.is_empty() && unrecorded.is_empty() {
                        p { "None: every result and conjecture names one." }
                    }
                }
                p.known-words {
                    "To add a condition: " code { "dlt new assumption \"<Name>\" --axis " (axis.key()) } ". "
                    (ctx.target_link("Note types and properties")) " says what belongs on which part."
                }
            }
        }
    };
    layout(ctx, &Page::of(&title, &about, &path), main)
}

/// The page "Conditions": the parts of a setup, with how many conditions the wiki holds on
/// each and how the statements stand to it.
pub fn index_page(ctx: &Ctx) -> String {
    let statements = ctx.statements();
    let named = named_sets(ctx.vault, ctx.an);
    let about = dlt_core::config::site_page("conditions").expect("a page of the site").about;
    let total = statements.notes.len();
    let complete = total - statements.unrecorded().len();
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Conditions" }
                p.page-summary { (about) }
            }
            div.body {
                p {
                    "A theorem holds under assumptions, and an observation is made in a setup. The wiki writes both in the same way: "
                    "as conditions, each a note of its own, and each on one part of the setup. "
                    "A theorem and an observation can then be put side by side, part by part, to see where the one covers the other and where they differ."
                }
                table.known-matrix.parts-table {
                    thead {
                        tr {
                            th { "Part of the setup" }
                            th { "A condition on it fixes" }
                            th { "Conditions" }
                            th { "Statements under one" }
                            th { "Hold for any" }
                            th { "Not recorded" }
                        }
                    }
                    tbody {
                        @for axis in Axis::ALL {
                            tr {
                                th scope="row" { a href={ (ctx.prefix) (axis_path(axis)) } { (axis.label()) } }
                                td { (axis.fixes()) }
                                td.number { (conditions(ctx.vault, axis).len()) }
                                td.number { (statements.conditioned(axis).len()) }
                                td.number { @if axis.is_setup() { (statements.standing(axis, &Stand::Any).len()) } }
                                td.number { @if axis.is_setup() { (statements.standing(axis, &Stand::Unrecorded).len()) } }
                            }
                        }
                    }
                }
                p {
                    "The wiki holds " (crate::page::counted(total, "result or conjecture", "results and conjectures")) ", and "
                    strong { (complete) } " of them say how they stand to every part of the setup. "
                    "The last row is no part of a setup: it holds what a statement assumes about the run itself, which nobody chooses."
                }
                h2 #reading { "How a statement stands to a part" }
                ul {
                    li { strong { "Under conditions." } " A theorem, a derivation or a conjecture is about the setups that meet all of them. An observation names the setups that were tried, each on its own." }
                    li { strong { "Any." } " The statement holds whatever is chosen there, and says so." }
                    li { strong { "Not reported." } " An observation whose source does not say what was chosen." }
                    li { strong { "Not recorded." } " The page does not say yet. That is a gap in the page and no claim." }
                }
                p {
                    "The page of a result shows this as a table, and the command " code { "dlt compare \"<A>\" \"<B>\"" }
                    " puts two statements side by side. " (ctx.target_link("Note types and properties")) " has the rules."
                }
                @if !named.is_empty() {
                    h2 #named { "Named sets of conditions" }
                    p { "The standing assumptions of a paper, or a model with everything it fixes. Such a note restricts nothing itself and lists the conditions that it stands for." }
                    ul.page-list {
                        @for &set in &named {
                            li {
                                (ctx.note_link(set))
                                span.gloss { " — " (ctx.vault.notes[set].summary) }
                            }
                        }
                    }
                }
            }
        }
    };
    layout(ctx, &Page::of("Conditions", about, "conditions/"), main)
}

// ---- A subject, part by part ---------------------------------------------------------------

/// What statements stand under on one part of the setup: a condition, the page of an
/// architecture, or one of the ways of naming neither.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Condition(usize),
    /// The page of an architecture, by its name. It may be written or only planned.
    Page(String),
    Any,
    AsRun,
    Unreported,
    Unrecorded,
}

impl Entry {
    /// Its place among the rows of a part: what is named comes first, a gap last.
    fn rank(&self) -> usize {
        match self {
            Entry::Condition(_) | Entry::Page(_) => 0,
            Entry::Any => 1,
            Entry::AsRun => 2,
            Entry::Unreported => 3,
            Entry::Unrecorded => 4,
        }
    }

    /// Its name on a line of text.
    pub fn name(&self, vault: &Vault) -> String {
        match self {
            Entry::Condition(note) => vault.notes[*note].title.clone(),
            Entry::Page(page) => page_name(vault, page),
            Entry::Any => "any".to_string(),
            Entry::AsRun => "the sizes of the experiment".to_string(),
            Entry::Unreported => "not reported".to_string(),
            Entry::Unrecorded => "not recorded".to_string(),
        }
    }

    /// The word for it in data.
    pub fn key(&self) -> &'static str {
        match self {
            Entry::Condition(_) => "condition",
            Entry::Page(_) => "architecture",
            Entry::Any => "any",
            Entry::AsRun => "as-run",
            Entry::Unreported => "unreported",
            Entry::Unrecorded => "unrecorded",
        }
    }
}

/// One row of a subject's table: an entry of a part, and the statements that stand under it.
#[derive(Clone, Debug)]
pub struct PartRow {
    pub entry: Entry,
    pub statements: Vec<usize>,
}

/// Statements by the part of the setup. For each of the seven parts: the conditions that any
/// of the statements names on it, each with the statements under it and the one with the most
/// statements first; then the statements that hold whatever the part is, those that were run
/// at given sizes, those whose source does not report the part and those that leave it out.
pub fn by_part(vault: &Vault, an: &Analysis, statements: &[usize]) -> Vec<(Axis, Vec<PartRow>)> {
    let settings: Vec<Setting> = statements
        .iter()
        .map(|&statement| setting::setting(vault, &an.relations, statement))
        .collect();
    Axis::SETUP
        .iter()
        .map(|&axis| {
            let mut rows: Vec<PartRow> = Vec::new();
            let mut put = |entry: Entry, statement: usize| match rows.iter_mut().find(|row| row.entry == entry) {
                Some(row) if row.statements.contains(&statement) => {}
                Some(row) => row.statements.push(statement),
                None => rows.push(PartRow {
                    entry,
                    statements: vec![statement],
                }),
            };
            for (&statement, found) in statements.iter().zip(&settings) {
                match found.stand(axis) {
                    Stand::Under(held) => {
                        for h in held {
                            put(Entry::Condition(h.note), statement);
                        }
                        if axis == Axis::Architecture {
                            for page in &found.architectures {
                                let name = vault.resolve(page).map_or_else(|| page.clone(), |i| vault.notes[i].name.clone());
                                put(Entry::Page(name), statement);
                            }
                        }
                    }
                    Stand::Any => put(Entry::Any, statement),
                    Stand::AsRun => put(Entry::AsRun, statement),
                    Stand::Unreported => put(Entry::Unreported, statement),
                    Stand::Unrecorded => put(Entry::Unrecorded, statement),
                }
            }
            rows.sort_by(|a, b| {
                a.entry
                    .rank()
                    .cmp(&b.entry.rank())
                    .then_with(|| b.statements.len().cmp(&a.statements.len()))
                    .then_with(|| a.entry.name(vault).to_lowercase().cmp(&b.entry.name(vault).to_lowercase()))
            });
            (axis, rows)
        })
        .collect()
}

/// The statements on a subject in the order of its table: by how they are known, then by
/// title. A statement is counted once, however many settings it names.
pub fn statements_of(vault: &Vault, topic: &Topic) -> Vec<(usize, How)> {
    let mut statements: Vec<(usize, How)> = topic.claims.iter().map(|claim| (claim.note, claim.how)).collect();
    statements.sort_by_key(|&(note, how)| (how, vault.notes[note].title.to_lowercase()));
    statements.dedup_by_key(|(note, _)| *note);
    statements
}

/// What a statement says of a subject: that it occurs in the statement's setting, that it
/// does not, and why it occurs. A statement that only bears on the subject says none of these.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stance {
    pub shows: bool,
    pub excludes: bool,
    pub explains: bool,
}

impl Stance {
    /// The words for it after the name of a statement.
    pub fn words(self) -> Vec<&'static str> {
        [
            (self.shows, "shows it"),
            (self.excludes, "excludes it"),
            (self.explains, "explains it"),
        ]
        .into_iter()
        .filter_map(|(holds, words)| holds.then_some(words))
        .collect()
    }
}

/// What a statement says of a subject, from its `shows`, `excludes` and `explains`.
pub fn stance(vault: &Vault, statement: usize, subject: usize) -> Stance {
    let names = |key: &str| {
        vault.notes[statement]
            .linked(key)
            .iter()
            .any(|link| vault.resolve(&link.target) == Some(subject))
    };
    Stance {
        shows: names("shows"),
        excludes: names("excludes"),
        explains: names("explains"),
    }
}

/// Whether a subject has a table by part: it needs two statements, and one of them has to
/// say something about some part.
fn has_parts(parts: &[(Axis, Vec<PartRow>)], statements: usize) -> bool {
    statements > 1 && parts.iter().any(|(_, rows)| rows.iter().any(|row| row.entry != Entry::Unrecorded))
}

/// A subject by the part of the setup as text, for the command `known`.
pub fn topic_text(vault: &Vault, an: &Analysis, topic: &Topic) -> String {
    let statements = statements_of(vault, topic);
    let notes: Vec<usize> = statements.iter().map(|&(note, _)| note).collect();
    let parts = by_part(vault, an, &notes);
    if !has_parts(&parts, notes.len()) {
        return String::new();
    }
    let mut out = String::from("  by the part of the setup:\n");
    for (axis, rows) in &parts {
        out.push_str(&format!("    {}\n", axis.key()));
        for row in rows {
            let names: Vec<String> = row
                .statements
                .iter()
                .map(|&statement| {
                    let how = statements
                        .iter()
                        .find(|&&(note, _)| note == statement)
                        .map_or("", |&(_, how)| how.key());
                    let mut words = vec![how];
                    words.extend(stance(vault, statement, topic.note).words());
                    format!("{} ({})", vault.notes[statement].name, words.join(", "))
                })
                .collect();
            out.push_str(&format!("      {}: {}\n", row.entry.name(vault), names.join("; ")));
        }
    }
    out
}

/// A subject by the part of the setup as data.
pub fn topic_json(vault: &Vault, an: &Analysis, topic: &Topic) -> Value {
    let statements = statements_of(vault, topic);
    let notes: Vec<usize> = statements.iter().map(|&(note, _)| note).collect();
    let parts: Vec<Value> = by_part(vault, an, &notes)
        .iter()
        .map(|(axis, rows)| {
            let rows: Vec<Value> = rows
                .iter()
                .map(|row| {
                    json!({
                        "stand": row.entry.key(),
                        "name": match &row.entry {
                            Entry::Condition(_) | Entry::Page(_) => Some(row.entry.name(vault)),
                            _ => None,
                        },
                        "statements": row.statements.iter().map(|&statement| vault.notes[statement].name.as_str()).collect::<Vec<_>>(),
                    })
                })
                .collect();
            json!({ "part": axis.key(), "rows": rows })
        })
        .collect();
    let claims: Vec<Value> = statements
        .iter()
        .map(|&(statement, how)| {
            let says = stance(vault, statement, topic.note);
            json!({
                "name": vault.notes[statement].name,
                "how": how.key(),
                "shows": says.shows,
                "excludes": says.excludes,
                "explains": says.explains,
            })
        })
        .collect();
    json!({ "statements": claims, "parts": parts })
}

/// The filter uses the very same rows as the table. Only named conditions can be
/// selected. "Any", missing information and the sizes of a run are not conditions.
fn condition_filter(vault: &Vault, parts: &[(Axis, Vec<PartRow>)], number: impl Fn(usize) -> usize) -> Markup {
    let mut groups = parts
        .iter()
        .filter(|(_, rows)| rows.iter().any(|row| row.entry.rank() == 0))
        .peekable();
    if groups.peek().is_none() {
        return html! {};
    }
    html! {
        div.parts-filter #parts-filter hidden {
            label for="parts-add" { "Find statements by condition" }
            div.parts-controls {
                select #parts-add aria-describedby="parts-help" {
                    option value="" { "Choose a condition…" }
                    @for (axis, rows) in groups {
                        optgroup label=(axis.label()) {
                            @for row in rows {
                                @let slug = match &row.entry {
                                    Entry::Condition(note) => vault.notes[*note].slug.clone(),
                                    Entry::Page(page) => slugify(page),
                                    _ => continue,
                                };
                                @let numbers = row.statements.iter().map(|&s| number(s).to_string()).collect::<Vec<_>>();
                                option value=(slug) data-statements=(numbers.join(" ")) {
                                    (row.entry.name(vault))
                                }
                            }
                        }
                    }
                }
                button #parts-apply type="button" disabled { "Add" }
                button #parts-clear type="button" disabled { "Clear" }
            }
            p.known-words #parts-help {
                "Find statements listed under every condition you choose. A theorem may require further assumptions. "
                "An experiment may have tested the conditions in separate runs."
            }
            div.parts-choices #parts-choices {}
            div #parts-count role="status" {}
        }
    }
}

/// On an article that has statements on its subject: the statements by the part of the setup,
/// a row for each condition and a column for how a statement is known.
pub fn topic_section(ctx: &Ctx, topic: &Topic) -> Markup {
    let statements = statements_of(ctx.vault, topic);
    let notes: Vec<usize> = statements.iter().map(|&(note, _)| note).collect();
    let parts = by_part(ctx.vault, ctx.an, &notes);
    if !has_parts(&parts, notes.len()) {
        return html! {};
    }
    let columns: Vec<How> = How::ALL.into_iter().filter(|&how| topic.has(how)).collect();
    let number = |statement: usize| notes.iter().position(|&note| note == statement).map_or(0, |at| at + 1);
    let gaps = parts.iter().any(|(_, rows)| rows.iter().any(|row| row.entry == Entry::Unrecorded));
    let says: Vec<Stance> = notes.iter().map(|&note| stance(ctx.vault, note, topic.note)).collect();
    let excluded = says.iter().any(|stance| stance.excludes);
    let numbers = |row: &PartRow, how: How, excluding: bool| -> Vec<usize> {
        row.statements
            .iter()
            .copied()
            .filter(|&statement| statements.contains(&(statement, how)) && says[number(statement) - 1].excludes == excluding)
            .collect()
    };
    let links = |list: &[usize]| {
        html! {
            @for (n, &statement) in list.iter().enumerate() {
                @if n > 0 { ", " }
                a href={ (ctx.href(statement)) "#setting" } title=(ctx.vault.notes[statement].title) { (number(statement)) }
            }
        }
    };
    html! {
        section.setting {
            h2 #parts { "Under which conditions" }
            (condition_filter(ctx.vault, &parts, number))
            p.known-words {
                "The same statements by the part of the setup: a row for each condition that one of them names, a column for how a statement is known. "
                "A number stands for a statement of the list under the table. "
                "A theorem holds under all of its conditions on a part together, and an observation was made in each of its setups. "
                @if excluded { "A number after \"not:\" is a statement which says that the subject does not occur in its setting. " }
                a href={ (ctx.prefix) "conditions/" } { "Every condition of the wiki" } "."
            }
            table.known-table.parts-of-topic {
                thead {
                    tr {
                        th { "Part" }
                        th { "Condition" }
                        @for how in &columns { th class={ "how-" (how.key()) } { (how.heading()) } }
                    }
                }
                tbody {
                    @for (axis, rows) in &parts {
                        @for (k, row) in rows.iter().enumerate() {
                            tr.first-of-part[k == 0] {
                                @if k == 0 {
                                    th scope="rowgroup" rowspan=(rows.len()) {
                                        a href={ (ctx.prefix) (axis_path(*axis)) } title=(axis.fixes()) { (axis.label()) }
                                    }
                                }
                                td.part-entry.no-condition[row.entry.rank() > 0] {
                                    @match &row.entry {
                                        Entry::Condition(note) => (ctx.note_link(*note)),
                                        Entry::Page(page) => (ctx.target_link(page)),
                                        Entry::Any => "Any",
                                        Entry::AsRun => "The sizes of the experiment",
                                        Entry::Unreported => "Not reported by the source",
                                        Entry::Unrecorded => "Not recorded",
                                    }
                                }
                                @for &how in &columns {
                                    td.part-numbers {
                                        @let (occurs, not) = (numbers(row, how, false), numbers(row, how, true));
                                        (links(&occurs))
                                        @if !not.is_empty() {
                                            @if !occurs.is_empty() { " " }
                                            span.part-excludes { "not: " (links(&not)) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ol.parts-statements {
                @for &(statement, how) in &statements {
                    li {
                        (ctx.note_link(statement))
                        " " span class={ "how how-" (how.key()) } { (how.key()) }
                        @for words in stance(ctx.vault, statement, topic.note).words() { " " span.stance { (words) } }
                        @if let Some(paper) = ctx.vault.notes[statement].linked("source").first().and_then(|link| ctx.vault.resolve(&link.target)) {
                            " " span.known-source { "(" (ctx.cite_link(paper)) ")" }
                        }
                    }
                }
            }
            @if gaps {
                p.known-words {
                    "\"Not recorded\" is a gap in the page of the statement and no claim: it does not yet say what its source assumes there."
                }
            }
        }
    }
}
