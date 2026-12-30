//! Whole-vault analysis: render every note, build the typed graph, and run the checks that
//! need more than one note (unknown links, typed properties, cycles, orphans).

use std::collections::{BTreeMap, BTreeSet};

use crate::bib;
use crate::catalogue::Datum;
use crate::config::{Config, NavItem, OPEN_PAGE, SITE_PAGES, SitePage, site_page};
use crate::model::{Axis, DEPENDENCY_PROPS, Diagnostic, Form, LINK_PROPS, NoteType, Severity, article_keys, family_keys, link_prop};
use crate::notation::{self, Notation};
use crate::render::{LinkPart, Rendered, Resolved, render};
use crate::setting;
use crate::vault::{NAME_MOST, Note, Vault, is_valid_name, norm, slugify};

/// An item of the sidebar: a note, or a page that the site builds itself.
#[derive(Clone, Copy, Debug)]
pub enum NavEntry {
    Note(usize),
    Page(&'static SitePage),
}

/// A page that is linked to but not written yet.
pub struct Wanted {
    pub name: String,
    pub slug: String,
    /// The one-line description given where a hub lists the page.
    pub gloss: Option<String>,
    /// What the page is going to be: the type that the hubs give it, or a concept.
    pub kind: NoteType,
    /// For a planned entry of the catalogue, a definition: its family.
    pub family: Option<&'static str>,
    /// Hubs that list the page. A wanted page must be listed on at least one.
    pub listed_on: Vec<usize>,
    pub linked_from: Vec<usize>,
}

/// A typed link between two notes that both exist.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Relation {
    pub from: usize,
    pub to: usize,
    /// Position of the property in [`LINK_PROPS`].
    pub prop: usize,
    /// Read off the text of a statement, not declared in its front matter.
    pub derived: bool,
}

pub struct Analysis {
    pub rendered: Vec<Rendered>,
    /// For each note, the notes that link to it.
    pub backlinks: Vec<Vec<usize>>,
    /// For each note, the paper notes it cites, including those cited by statements it embeds.
    pub cites: Vec<Vec<usize>>,
    /// For each note, the notes its body links to or embeds.
    pub links: Vec<Vec<usize>>,
    /// For each note, the unwritten pages its body links to.
    pub wanted_links: Vec<Vec<String>>,
    pub wanted: BTreeMap<String, Wanted>,
    /// Every typed link, sorted by source, destination and property, without duplicates.
    pub relations: Vec<Relation>,
    /// Positions in `relations` for each destination, in the same order.
    by_destination: Vec<Vec<usize>>,
    /// For each note, the statements it embeds, in order of appearance.
    pub embeds: Vec<Vec<usize>>,
    /// For each statement, the notes that embed it.
    pub embedded_in: Vec<Vec<usize>>,
    /// Every declared symbol, and what each symbol means in each note.
    pub notation: Notation,
    /// Sidebar sections with their items resolved to notes.
    pub nav: Vec<(String, Vec<NavEntry>)>,
    /// For each note, the picture of its page, if it has one.
    pub pictures: Vec<Option<Picture>>,
    pub diagnostics: Vec<Diagnostic>,
}

/// The picture of a page: the figure that stands for the page at its top and wherever the
/// page is previewed.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// The name of the figure in `dlt-figures`.
    pub figure: String,
    /// The caption that the page itself gives the figure, where the picture is the first
    /// figure in its text.
    pub caption: Option<String>,
}

/// The picture of every note. A note names it with `image`. Without that it is the first
/// figure in the note's own text, or else the first figure that a `figure` block in the note
/// defines. An article that has none of these takes the figure that the first statement it
/// embeds defines. A statement that shows no figure takes the first figure whose caption links
/// to it: that figure illustrates the statement.
fn pictures(vault: &Vault, rendered: &[Rendered]) -> Vec<Option<Picture>> {
    // Every figure in the text of its own note, with the notes that its caption links to.
    let mut illustrated: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, page) in rendered.iter().enumerate() {
        for shown in page.figures.iter().filter(|shown| shown.note == i) {
            let linked = shown
                .caption
                .split("[[")
                .skip(1)
                .filter_map(|rest| rest.split_once("]]"))
                .map(|(link, _)| link.split(['|', '#']).next().unwrap_or(link).trim())
                .filter_map(|target| vault.resolve(target))
                .collect();
            illustrated.push((shown.id.clone(), linked));
        }
    }
    vault
        .notes
        .iter()
        .enumerate()
        .map(|(i, note)| {
            if !crate::vault::has_picture(note.kind) {
                return None;
            }
            if let Some(id) = &note.image {
                return dlt_figures::find(id).map(|figure| Picture {
                    figure: figure.id.to_string(),
                    caption: None,
                });
            }
            if let Some(own) = rendered[i].figures.iter().find(|shown| shown.note == i && shown.lead) {
                return Some(Picture {
                    figure: own.id.clone(),
                    caption: Some(own.caption.clone()),
                });
            }
            let defined = |id: &String| Picture {
                figure: id.clone(),
                caption: None,
            };
            if let Some(id) = note.figures.first() {
                return Some(defined(id));
            }
            if note.kind.is_knowledge()
                && let Some(id) = rendered[i].embeds.iter().find_map(|embed| vault.notes[embed.to].figures.first())
            {
                return Some(defined(id));
            }
            if !note.kind.is_statement() {
                return None;
            }
            illustrated.iter().find(|(_, linked)| linked.contains(&i)).map(|(id, _)| Picture {
                figure: id.clone(),
                caption: None,
            })
        })
        .collect()
}

impl Analysis {
    pub fn errors(&self) -> usize {
        self.diagnostics.iter().filter(|d| d.severity == Severity::Error).count()
    }

    pub fn warnings(&self) -> usize {
        self.diagnostics.len() - self.errors()
    }

    /// The relations of one note in the order of the whole graph. Those with a common
    /// source are already consecutive. Only the other direction needs an index.
    pub fn relations_from(&self, note: usize) -> impl Iterator<Item = &Relation> {
        let first = self.relations.partition_point(|r| r.from < note);
        self.relations[first..].iter().take_while(move |r| r.from == note)
    }

    /// Relations pointing to a note, in order of source and then property.
    pub fn relations_to(&self, note: usize) -> impl Iterator<Item = &Relation> {
        self.by_destination.get(note).into_iter().flatten().map(|&i| &self.relations[i])
    }

    /// Notes that `note` points to through the link property `key`, declared or derived.
    pub fn outgoing(&self, note: usize, key: &str) -> Vec<usize> {
        let prop = link_prop(key);
        self.relations_from(note).filter(|r| r.prop == prop).map(|r| r.to).collect()
    }

    /// Notes that point to `note` through the link property `key`.
    pub fn incoming(&self, note: usize, key: &str) -> Vec<usize> {
        let prop = link_prop(key);
        self.relations_to(note).filter(|r| r.prop == prop).map(|r| r.from).collect()
    }
}

/// What to read before a note, in an order to read it in: the notes that its prerequisites
/// name, with their own prerequisites, each after the notes it rests on and otherwise in the
/// order in which the notes name them. The note itself is not in it. A cycle, which the checks
/// report as an error, is cut where it closes.
pub fn reading_path(vault: &Vault, note: usize) -> Vec<usize> {
    fn visit(vault: &Vault, at: usize, seen: &mut [bool], out: &mut Vec<usize>) {
        seen[at] = true;
        for link in vault.notes[at].linked("prerequisites") {
            if let Some(next) = vault.resolve(&link.target)
                && !seen[next]
            {
                visit(vault, next, seen, out);
            }
        }
        out.push(at);
    }
    let mut seen = vec![false; vault.notes.len()];
    let mut out = Vec::new();
    visit(vault, note, &mut seen, &mut out);
    // The note itself is the last to be finished.
    out.pop();
    out
}

/// Path from a note's page back to the site root.
pub fn prefix_for(note: &Note) -> &'static str {
    if note.kind == NoteType::Home { "" } else { "../../" }
}

pub fn analyze(cfg: &Config, vault: &Vault) -> Analysis {
    let n = vault.notes.len();
    let mut diags = vault.diagnostics.clone();
    // First pass: read every note for its links, embeds and formulas.
    let mut rendered: Vec<Rendered> = crate::parallel::map(n, |i| render(vault, i, prefix_for(&vault.notes[i]), None));

    let mut backlinks: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    let mut cites: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    let mut links: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    let mut wanted_links: Vec<BTreeSet<String>> = vec![BTreeSet::new(); n];
    let mut embeds: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut embedded_in: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    // Keyed by (from, to, property); the value says whether the link was only derived.
    let mut relations: BTreeMap<(usize, usize, usize), bool> = BTreeMap::new();
    let mut wanted: BTreeMap<String, Wanted> = BTreeMap::new();
    // Links to unwritten pages from outside the hubs: (note, line, normalised name, as written).
    let mut unlisted: Vec<(usize, usize, String, String)> = Vec::new();
    // Links to entries of the catalogue that are not written yet, to be compared with what the
    // hubs plan: (note, line, as written, property, the families it takes, or any if empty).
    let mut entry_links: Vec<(usize, usize, String, &'static str, Vec<&'static str>)> = Vec::new();
    // What is wrong with an entry of the catalogue in a property that takes entries of these
    // families, or of any family if none are named.
    let misfit = |to: usize, families: &[&str]| -> Option<String> {
        let target = &vault.notes[to];
        match target.family {
            _ if target.kind != NoteType::Definition => Some(format!("[[{}]] is {}", target.name, target.kind.with_article())),
            None => Some(format!(
                "[[{}]] is a definition with no `family`, and so no entry of the catalogue",
                target.name
            )),
            Some(family) if !families.is_empty() && !families.contains(&family.key) => {
                Some(format!("[[{}]] is an entry of the family {}", target.name, family.key))
            }
            Some(_) => None,
        }
    };
    let entries_of = |families: &[&str]| -> String {
        match families {
            [] => "entries of the catalogue".to_string(),
            [one] => format!("entries of the family {one}"),
            many => format!("entries of the families {}", many.join(" or ")),
        }
    };

    let mut record_missing = |from: usize, line: usize, key: &str, written: &str, wanted: &mut BTreeMap<String, Wanted>| {
        let is_hub = vault.notes[from].kind == NoteType::Hub;
        let entry = wanted.entry(key.to_string()).or_insert_with(|| Wanted {
            name: written.to_string(),
            slug: slugify(written),
            gloss: None,
            kind: NoteType::Concept,
            family: None,
            listed_on: Vec::new(),
            linked_from: Vec::new(),
        });
        let list = if is_hub { &mut entry.listed_on } else { &mut entry.linked_from };
        if !list.contains(&from) {
            list.push(from);
        }
        if is_hub && entry.listed_on.len() == 1 {
            entry.name = written.to_string();
        }
        if !is_hub {
            unlisted.push((from, line, key.to_string(), written.to_string()));
        }
    };

    for (from, note) in vault.notes.iter().enumerate() {
        // Links in the body.
        for link in &rendered[from].links {
            match &link.to {
                Resolved::Note(to) => {
                    links[from].insert(*to);
                    if *to != from {
                        backlinks[*to].insert(from);
                    }
                    if vault.notes[*to].kind == NoteType::Paper {
                        cites[from].insert(*to);
                    }
                    // What a statement mentions, it depends on: the definitions and results
                    // named in its text, and the lemmas named in its proof.
                    if note.kind.is_statement() && *to != from {
                        let key = match (link.part, vault.notes[*to].kind) {
                            (LinkPart::Statement, NoteType::Definition | NoteType::Result) => Some("uses"),
                            (LinkPart::Statement, NoteType::Assumption) => Some("assumes"),
                            (LinkPart::Proof, NoteType::Definition | NoteType::Result) if note.kind == NoteType::Result => {
                                Some("proof-uses")
                            }
                            _ => None,
                        };
                        if let Some(key) = key {
                            relations.entry((from, *to, link_prop(key))).or_insert(true);
                        }
                    }
                }
                Resolved::Missing { key, written } => {
                    wanted_links[from].insert(written.clone());
                    record_missing(from, link.line, key, written, &mut wanted);
                }
            }
        }
        // Embedded statements.
        for embed in &rendered[from].embeds {
            let statement = &vault.notes[embed.to];
            links[from].insert(embed.to);
            backlinks[embed.to].insert(from);
            embedded_in[embed.to].insert(from);
            if !embeds[from].contains(&embed.to) {
                embeds[from].push(embed.to);
            }
            if statement.is_original() {
                diags.push(Diagnostic::error(
                    "original-in-article",
                    &note.display_path,
                    Some(embed.line),
                    format!(
                        "[[{}]] is an original contribution, and articles embed published statements only; it is listed on the pages named in its `about` property",
                        statement.name
                    ),
                ));
            }
        }
        // Links in typed properties.
        for (p, prop) in LINK_PROPS.iter().enumerate() {
            for link in &note.links[p] {
                match vault.resolve(&link.target) {
                    Some(to) if to == from => diags.push(Diagnostic::error(
                        "self-link",
                        &note.display_path,
                        Some(link.line),
                        format!("`{}` lists the note itself", prop.key),
                    )),
                    Some(to) => {
                        backlinks[to].insert(from);
                        let kind = vault.notes[to].kind;
                        if !prop.targets.is_empty() && !prop.targets.contains(&kind) {
                            let expected: Vec<&str> = prop.targets.iter().map(|t| t.key()).collect();
                            diags.push(Diagnostic::error(
                                "wrong-link-type",
                                &note.display_path,
                                Some(link.line),
                                format!(
                                    "`{}` must point to notes of type {}, but [[{}]] is a {}",
                                    prop.key,
                                    expected.join(" or "),
                                    link.target,
                                    kind.key()
                                ),
                            ));
                        } else if prop.conditions && kind == NoteType::Definition && !vault.notes[to].is_condition() {
                            let instead = if prop.key == "assumes" {
                                "name it in `uses` if the statement is only phrased in terms of it"
                            } else {
                                "a definition that is no part of a setup claims nothing, and nothing follows from it or implies it"
                            };
                            diags.push(Diagnostic::error(
                                "wrong-link-type",
                                &note.display_path,
                                Some(link.line),
                                format!(
                                    "`{}` points to a definition only if the definition is a part of a setup, and [[{}]] has no `axis`: {instead}",
                                    prop.key, link.target
                                ),
                            ));
                        } else if !prop.kinds.is_empty()
                            && kind == NoteType::Definition
                            && !vault.notes[to]
                                .definition_kind
                                .as_deref()
                                .is_some_and(|defined| prop.kinds.contains(&defined))
                        {
                            let wanted: Vec<String> = prop.kinds.iter().map(|kind| format!("`kind: {kind}`")).collect();
                            let is = match vault.notes[to].definition_kind.as_deref() {
                                Some(defined) => format!("has `kind: {defined}`"),
                                None => "has no `kind`".to_string(),
                            };
                            diags.push(Diagnostic::error(
                                "wrong-link-type",
                                &note.display_path,
                                Some(link.line),
                                format!(
                                    "`{}` points to a definition only if it is one with {}, and [[{}]] {is}: name it in `uses` if the statement is only phrased in terms of it",
                                    prop.key,
                                    wanted.join(" or "),
                                    link.target
                                ),
                            ));
                        } else if let Some(why) = matches!(prop.key, "variant-of" | "built-from")
                            .then(|| {
                                let families: Vec<&str> = match (prop.key, note.family) {
                                    ("variant-of", Some(family)) => vec![family.key],
                                    _ => Vec::new(),
                                };
                                misfit(to, &families).map(|why| format!("`{}` takes {}, and {why}", prop.key, entries_of(&families)))
                            })
                            .flatten()
                        {
                            diags.push(Diagnostic::error("wrong-link-type", &note.display_path, Some(link.line), why));
                        } else if prop.key == "implies" && note.kind == NoteType::Definition && !note.is_condition() {
                            diags.push(Diagnostic::error(
                                "wrong-link-type",
                                &note.display_path,
                                Some(link.line),
                                "a definition claims nothing, so nothing follows from it: `implies` is for a definition only if it is a part of a setup, with an `axis`, and then orders it with other conditions".to_string(),
                            ));
                        } else {
                            relations.insert((from, to, p), false);
                            if kind == NoteType::Paper {
                                cites[from].insert(to);
                            }
                        }
                    }
                    None => {
                        record_missing(from, link.line, &norm(&link.target), &link.target, &mut wanted);
                        match (prop.key, note.family) {
                            ("variant-of", Some(family)) => {
                                entry_links.push((from, link.line, link.target.clone(), prop.key, vec![family.key]));
                            }
                            ("built-from", Some(_)) => entry_links.push((from, link.line, link.target.clone(), prop.key, Vec::new())),
                            _ => {}
                        }
                    }
                }
            }
        }
        // The properties of an entry's family that name other entries: what it is built from.
        if let Some(family) = note.family {
            let built_from = link_prop("built-from");
            for (prop, value) in family.props().zip(&note.values) {
                let (Form::Entries { families, .. }, Some(Datum::Links(targets))) = (prop.form, value) else {
                    continue;
                };
                for link in targets {
                    match vault.resolve(&link.target) {
                        Some(to) if to == from => diags.push(Diagnostic::error(
                            "self-link",
                            &note.display_path,
                            Some(link.line),
                            format!("`{}` names the note itself", prop.key),
                        )),
                        Some(to) => {
                            backlinks[to].insert(from);
                            match misfit(to, families) {
                                Some(why) => diags.push(Diagnostic::error(
                                    "wrong-link-type",
                                    &note.display_path,
                                    Some(link.line),
                                    format!("`{}` takes {}, and {why}", prop.key, entries_of(families)),
                                )),
                                None => {
                                    relations.entry((from, to, built_from)).or_insert(true);
                                }
                            }
                        }
                        None => {
                            record_missing(from, link.line, &norm(&link.target), &link.target, &mut wanted);
                            entry_links.push((from, link.line, link.target.clone(), prop.key, families.to_vec()));
                        }
                    }
                }
            }
        }
    }

    // A page that shows a statement also cites what the statement cites.
    for from in 0..n {
        for &statement in &embeds[from] {
            let inherited: Vec<usize> = cites[statement].iter().copied().collect();
            cites[from].extend(inherited);
        }
    }
    let relations: Vec<Relation> = relations
        .into_iter()
        .map(|((from, to, prop), derived)| Relation { from, to, prop, derived })
        .collect();
    let mut by_destination = vec![Vec::new(); n];
    for (i, relation) in relations.iter().enumerate() {
        by_destination[relation.to].push(i);
    }

    // A link to an unwritten page is fine only if a hub lists that page: the hubs are the
    // register of planned pages, which is what separates a red link from a typo.
    for (from, line, key, written) in unlisted {
        if wanted.get(&key).is_some_and(|w| w.listed_on.is_empty()) {
            diags.push(Diagnostic::error(
                "unknown-link",
                &vault.notes[from].display_path,
                Some(line),
                format!(
                    "[[{written}]] matches no note and no hub lists it as planned; fix the name, write the note, or add it to a hub first"
                ),
            ));
        }
    }

    // A planned page will become a file, so its name must already be a valid file name.
    for w in wanted.values() {
        if let Some(&hub) = w.listed_on.first()
            && w.name.len() > NAME_MOST
        {
            diags.push(Diagnostic::error(
                "bad-planned-name",
                &vault.notes[hub].display_path,
                None,
                format!(
                    "the planned page [[{}]] could not be created under that name: it has {} characters, and a name has at most {NAME_MOST}",
                    w.name,
                    w.name.len()
                ),
            ));
        }
        if let Some(&hub) = w.listed_on.first()
            && !is_valid_name(&w.name)
        {
            diags.push(Diagnostic::error(
                "bad-planned-name",
                &vault.notes[hub].display_path,
                None,
                format!(
                    "the planned page [[{}]] could not be created under that name: use only ASCII letters, digits, spaces and - , ' ( ), and a dot between two letters or digits",
                    w.name
                ),
            ));
        }
    }

    // One-line descriptions of planned pages, taken from the hub lists.
    for note in vault.notes.iter().filter(|note| note.kind == NoteType::Hub) {
        for listed in hub_entries(&note.body) {
            if let Some(entry) = wanted.get_mut(&norm(&listed.target))
                && entry.gloss.is_none()
                && !listed.gloss.is_empty()
            {
                entry.gloss = Some(listed.gloss);
            }
        }
    }

    // What the hubs plan each page to be. A hub says it for the whole of its list with
    // `lists:`, and an entry says it for itself in brackets after its link. A page about
    // which no hub says anything is a concept. The type of a page is thus decided where the
    // page is planned, and whoever writes it finds it there. A family of the catalogue in the
    // brackets plans a definition that is an entry of that family.
    let mut plan_of_note: Vec<Vec<(usize, Plan)>> = vec![Vec::new(); n];
    let mut plan_of_wanted: BTreeMap<String, Vec<(usize, Plan)>> = BTreeMap::new();
    for (hub, note) in vault.notes.iter().enumerate().filter(|(_, note)| note.kind == NoteType::Hub) {
        for entry in hub_entries(&note.body) {
            let stated = match &entry.kind {
                Some(key) => match NoteType::from_key(key).filter(|kind| kind.is_plannable()) {
                    Some(kind) => Some(Plan { kind, family: None }),
                    None => match crate::model::family(key) {
                        Some(family) => Some(Plan {
                            kind: NoteType::Definition,
                            family: Some(family.key),
                        }),
                        None => {
                            diags.push(Diagnostic::error(
                                "bad-planned-type",
                                &note.display_path,
                                Some(note.body_line + entry.line),
                                format!(
                                    "[[{}]] is listed as \"{key}\", which is no type of article and no family of the catalogue; the types are {}, path for a learning path, and the families {}",
                                    entry.target,
                                    article_keys(),
                                    family_keys()
                                ),
                            ));
                            None
                        }
                    },
                },
                None => note.lists.map(|kind| Plan { kind, family: None }),
            };
            let Some(plan) = stated else { continue };
            match vault.resolve(&entry.target) {
                // The name is taken by a note of another sort, such as a paper under its
                // title: the page that the hub plans could never be written under it.
                Some(to) if !plan.fits(vault.notes[to].kind) => {
                    let instead = if plan.family.is_some() {
                        format!(", such as \"{} (definition)\"", entry.target)
                    } else {
                        String::new()
                    };
                    diags.push(Diagnostic::error(
                        "planned-name-taken",
                        &note.display_path,
                        Some(note.body_line + entry.line),
                        format!(
                            "[[{}]] is listed as {}, but the name leads to {} ({}): two notes cannot have one name, so give the planned page another{instead}",
                            entry.target,
                            plan.words(),
                            vault.notes[to].kind.with_article(),
                            vault.notes[to].display_path
                        ),
                    ));
                }
                Some(to) => plan_of_note[to].push((hub, plan)),
                None => plan_of_wanted.entry(norm(&entry.target)).or_default().push((hub, plan)),
            }
        }
    }
    // The one type that the hubs give a page, with the hub that gives it. Two hubs that give
    // two types are reported once, on the page of the second hub.
    let settle = |name: &str, plans: &[(usize, Plan)], diags: &mut Vec<Diagnostic>| -> Option<(usize, Plan)> {
        let &(first, plan) = plans.first()?;
        if let Some(&(other, another)) = plans.iter().find(|other| other.1 != plan) {
            diags.push(Diagnostic::error(
                "planned-as-two-types",
                &vault.notes[other].display_path,
                None,
                format!(
                    "[[{name}]] is listed as {} here and as {} on [[{}]]; a page has one type, so say the same on both hubs, with ({}) after the link where the hub lists another type",
                    another.words(),
                    plan.words(),
                    vault.notes[first].name,
                    plan.key()
                ),
            ));
        }
        Some((first, plan))
    };
    for (key, w) in wanted.iter_mut() {
        if let Some((_, plan)) = plan_of_wanted.get(key).and_then(|plans| settle(&w.name, plans, &mut diags)) {
            w.kind = plan.kind;
            w.family = plan.family;
        }
    }
    for (i, note) in vault.notes.iter().enumerate() {
        if note.kind == NoteType::Definition {
            if let Some((hub, plan)) = settle(&note.name, &plan_of_note[i], &mut diags)
                && plan.family != note.family.map(|family| family.key)
            {
                let has = match note.family {
                    Some(family) => format!("its `family` is {}", family.key),
                    None => "it has no `family`".to_string(),
                };
                diags.push(Diagnostic::error(
                    "type-differs-from-plan",
                    &note.display_path,
                    Some(1),
                    format!(
                        "the hub [[{}]] lists this definition as {}, but {has}; change the note, or what the hub says",
                        vault.notes[hub].name,
                        plan.words()
                    ),
                ));
            }
            continue;
        }
        if !note.kind.is_knowledge() {
            continue;
        }
        match settle(&note.name, &plan_of_note[i], &mut diags) {
            Some((hub, plan)) if plan.kind != note.kind => diags.push(Diagnostic::error(
                "type-differs-from-plan",
                &note.display_path,
                Some(1),
                format!(
                    "the hub [[{}]] lists this page as {}, but its type is {}; change the type of the note, or what the hub says",
                    vault.notes[hub].name,
                    plan.words(),
                    note.kind.key()
                ),
            )),
            None if note.kind != NoteType::Concept => diags.push(Diagnostic::error(
                "type-differs-from-plan",
                &note.display_path,
                Some(1),
                format!(
                    "this page is {}, but no hub lists it as one. A page is a concept unless a hub says otherwise: with `lists: {}` in the properties of the hub, or with ({}) after the link to this page",
                    note.kind.with_article(),
                    note.kind.key(),
                    note.kind.key()
                ),
            )),
            _ => {}
        }
    }
    // A link to an entry of the catalogue that is not written yet leads to a page that the
    // hubs plan as an entry of a family that the link takes.
    for (from, line, written, key, families) in entry_links {
        let Some(w) = wanted.get(&norm(&written)) else { continue };
        let Some(&hub) = w.listed_on.first() else { continue };
        let fits = w.kind == NoteType::Definition && w.family.is_some_and(|family| families.is_empty() || families.contains(&family));
        if !fits {
            let plan = Plan {
                kind: w.kind,
                family: w.family,
            };
            diags.push(Diagnostic::error(
                "wrong-link-type",
                &vault.notes[from].display_path,
                Some(line),
                format!(
                    "`{key}` takes {}, and [[{written}]] is planned as {} on [[{}]]: plan it there with the family in brackets after the link",
                    entries_of(&families),
                    plan.words(),
                    vault.notes[hub].name
                ),
            ));
        }
    }

    // What a template tells the author to write is replaced by what the author wrote.
    for note in vault.notes.iter().filter(|note| note.review.as_deref() != Some("stub")) {
        let placeholders: Vec<String> = vault
            .placeholders(note.kind)
            .iter()
            .map(|line| line.replace("{{title}}", &note.name))
            .collect();
        for (line, text) in note.body.lines().enumerate() {
            if text.trim().len() >= 20 && placeholders.iter().any(|placeholder| placeholder == text.trim()) {
                diags.push(Diagnostic::error(
                    "template-text",
                    &note.display_path,
                    Some(note.body_line + line),
                    "this line is the template's instruction to the author; replace it with the text of the page, or delete it".to_string(),
                ));
            }
        }
    }

    // The sections of an article. Each type of article has an outline, which is the list of
    // headings in its template, and every page of that type has those sections in that
    // order. A page may have more sections; a stub is an outline and need not have them yet.
    for note in vault
        .notes
        .iter()
        .filter(|note| note.kind.is_knowledge() && note.review.as_deref() != Some("stub"))
    {
        let outline = vault.outline(note.kind);
        if outline.is_empty() {
            continue;
        }
        let sections = sections(&note.body);
        let template = format!("{}/meta/templates/{}.md", cfg.vault, note.kind.key());
        let mut last: Option<(usize, &str)> = None;
        for heading in outline {
            let Some(at) = sections.iter().position(|section| section.title.eq_ignore_ascii_case(heading)) else {
                diags.push(Diagnostic::error(
                    "missing-section",
                    &note.display_path,
                    Some(1),
                    format!(
                        "{} has the section \"## {heading}\", and this page does not. The outline is in {template}: {}. A section that has nothing to report says so in a sentence",
                        note.kind.with_article(),
                        outline.join(", ")
                    ),
                ));
                continue;
            };
            let section = &sections[at];
            if let Some((before, earlier)) = last
                && at < before
            {
                diags.push(Diagnostic::error(
                    "section-order",
                    &note.display_path,
                    Some(note.body_line + section.line),
                    format!(
                        "\"## {heading}\" comes after \"## {earlier}\" in {}: the order is {}",
                        note.kind.with_article(),
                        outline.join(", ")
                    ),
                ));
            }
            if section.empty {
                diags.push(Diagnostic::error(
                    "empty-section",
                    &note.display_path,
                    Some(note.body_line + section.line),
                    format!("the section \"## {heading}\" has no text; write it, or mark the page `review: stub`"),
                ));
            }
            last = Some((at, heading));
        }
    }

    // Orderings must not loop: what to read first, what a statement rests on, what is more general.
    let orderings: [(&str, &[&str], &str); 4] = [
        ("prerequisite-cycle", &["prerequisites"], "prerequisites form a cycle"),
        (
            "dependency-cycle",
            &DEPENDENCY_PROPS,
            "these statements depend on each other in a circle (through `assumes`, `uses`, `proof-uses` or links in their text)",
        ),
        ("generalizes-cycle", &["generalizes"], "`generalizes` forms a cycle"),
        ("variant-cycle", &["variant-of"], "`variant-of` forms a cycle"),
    ];
    for (code, keys, what) in orderings {
        let props: Vec<usize> = keys.iter().map(|key| link_prop(key)).collect();
        let mut edges: Vec<Vec<usize>> = vec![Vec::new(); n];
        for r in relations.iter().filter(|r| props.contains(&r.prop)) {
            edges[r.from].push(r.to);
        }
        for cycle in find_cycles(&edges) {
            let names: Vec<&str> = cycle.iter().map(|&i| vault.notes[i].name.as_str()).collect();
            let first = &vault.notes[cycle[0]];
            let line = props.iter().find_map(|&p| first.links[p].first()).map(|l| l.line);
            diags.push(Diagnostic::error(
                code,
                &first.display_path,
                line,
                format!("{what}: {} -> {}", names.join(" -> "), names[0]),
            ));
        }
    }

    // Conditions. An assumption says which part of the setup it restricts, unless it is a
    // named set of other conditions.
    let implies = link_prop("implies");
    for (i, note) in vault.notes.iter().enumerate() {
        if note.kind != NoteType::Assumption || note.is_condition() || setting::is_named_setting(vault, &relations, i) {
            continue;
        }
        // A value that is no part of a setup has been reported where the note was read.
        let lines: Vec<&str> = note.raw.lines().skip(1).take_while(|line| *line != "---").collect();
        let written = lines.iter().position(|line| line.starts_with("axis:")).is_some_and(|at| {
            let value = lines[at]["axis:".len()..].trim();
            (!value.is_empty() && value != "[]") || lines.get(at + 1).is_some_and(|next| next.trim_start().starts_with("- "))
        });
        if !written {
            diags.push(Diagnostic::error(
                "no-axis",
                &note.display_path,
                Some(1),
                format!(
                    "an assumption says which part of the setup it restricts: add `axis:` with one of {}. A note that only lists other conditions needs none, and names at least two of them in `assumes` or links to them in its statement",
                    Axis::keys(&Axis::ALL)
                ),
            ));
        }
    }
    // Between two conditions, `implies` orders the conditions on one part of the setup.
    let mut stronger: Vec<Vec<usize>> = vec![Vec::new(); n];
    for r in relations.iter().filter(|r| r.prop == implies) {
        let (from, to) = (&vault.notes[r.from], &vault.notes[r.to]);
        if !from.is_condition() || !to.is_condition() {
            continue;
        }
        stronger[r.from].push(r.to);
        if !from.axes.iter().any(|axis| to.axes.contains(axis)) {
            diags.push(Diagnostic::warning(
                "implies-across-axes",
                &from.display_path,
                from.links[implies].first().map(|link| link.line),
                format!(
                    "this condition restricts the {} and [[{}]] the {}: between two conditions, `implies` says that every setup that meets the one meets the other, on the same part of the setup",
                    Axis::keys(&from.axes),
                    to.name,
                    Axis::keys(&to.axes)
                ),
            ));
        }
    }
    // The order of two conditions is written once, on the stronger one.
    let generalizes = link_prop("generalizes");
    for r in relations.iter().filter(|r| r.prop == generalizes) {
        let (from, to) = (&vault.notes[r.from], &vault.notes[r.to]);
        if from.is_condition() && to.is_condition() {
            diags.push(Diagnostic::warning(
                "order-as-implies",
                &from.display_path,
                from.links[generalizes].first().map(|link| link.line),
                format!(
                    "the order of two conditions is written once, as `implies` on the stronger one: take [[{}]] out of `generalizes` here and name this note in its `implies`",
                    to.name
                ),
            ));
        }
    }
    for cycle in find_cycles(&stronger) {
        let names: Vec<&str> = cycle.iter().map(|&i| vault.notes[i].name.as_str()).collect();
        let first = &vault.notes[cycle[0]];
        diags.push(Diagnostic::warning(
            "equivalent-conditions",
            &first.display_path,
            first.links[implies].first().map(|link| link.line),
            format!(
                "these conditions imply each other, so they are one condition under several names: {} -> {}. Keep one note and make the other names its aliases",
                names.join(" -> "),
                names[0]
            ),
        ));
    }
    // A statement does not depend on a part of the setup and hold under a condition on it.
    for (i, note) in vault.notes.iter().enumerate() {
        if note.independent_of.is_empty() && note.unreported.is_empty() {
            continue;
        }
        let held = setting::held(&relations, i);
        for (key, axes) in [("independent-of", &note.independent_of), ("unreported", &note.unreported)] {
            for &axis in axes {
                if let Some(condition) = setting::on_axis(vault, &held, axis).first() {
                    let line = note.raw.lines().position(|l| l.starts_with(&format!("{key}:"))).map(|k| k + 1);
                    diags.push(Diagnostic::warning(
                        "axis-contradiction",
                        &note.display_path,
                        line,
                        format!(
                            "`{key}` lists `{}`, and the statement holds under [[{}]], which restricts it: take one of the two out",
                            axis.key(),
                            vault.notes[condition.note].name
                        ),
                    ));
                }
            }
        }
    }

    // The bibliography: one note for each paper, one spelling for each author.
    bib::check(vault, &mut diags);

    // Notation. A note may use the symbols declared by the statements it embeds and by
    // everything those rest on, so that a symbol is declared once, where it is introduced.
    let mut notation = notation::load(vault, &mut diags);
    let dependency_props: Vec<usize> = DEPENDENCY_PROPS.iter().map(|key| link_prop(key)).collect();
    let mut reach: Vec<Vec<usize>> = embeds.clone();
    for r in relations.iter().filter(|r| dependency_props.contains(&r.prop)) {
        reach[r.from].push(r.to);
    }
    let builds_on: Vec<Vec<usize>> = (0..n)
        .map(|start| {
            let mut seen = BTreeSet::from([start]);
            let mut order = Vec::new();
            let mut queue = reach[start].clone();
            while let Some(next) = queue.pop() {
                if seen.insert(next) {
                    order.push(next);
                    queue.extend(reach[next].iter().copied());
                }
            }
            order.sort_unstable();
            order
        })
        .collect();
    let formulas: Vec<Vec<crate::render::Formula>> = rendered.iter_mut().map(|r| std::mem::take(&mut r.formulas)).collect();
    notation::check(vault, &mut notation, &builds_on, &formulas, &mut diags);

    // Second pass: write the pages, now that every symbol has its meaning.
    let mut rendered: Vec<Rendered> = crate::parallel::map(n, |i| render(vault, i, prefix_for(&vault.notes[i]), Some(&notation)));
    for r in &mut rendered {
        diags.append(&mut r.diagnostics);
    }

    // Sidebar.
    let mut nav = Vec::new();
    let mut in_nav = BTreeSet::new();
    let open_hub = vault.hub_of(NoteType::OpenProblem);
    let named: BTreeSet<usize> = cfg
        .nav
        .iter()
        .flat_map(|section| &section.items)
        .filter_map(|item| match item {
            NavItem::Note(name) => vault.resolve(name),
            NavItem::Page { .. } => None,
        })
        .collect();
    for section in &cfg.nav {
        let mut items = Vec::new();
        for item in &section.items {
            match item {
                NavItem::Note(name) => match vault.resolve(name) {
                    Some(i) => {
                        items.push(NavEntry::Note(i));
                        in_nav.insert(i);
                    }
                    None => diags.push(Diagnostic::error(
                        "unknown-nav-item",
                        &cfg.file,
                        None,
                        format!("navigation item \"{name}\" matches no note"),
                    )),
                },
                // What is open is on the hub of the open problems, where there is one: the
                // item leads there, and a sidebar that names both shows the hub once.
                NavItem::Page { page } if page == OPEN_PAGE && open_hub.is_some() => {
                    if let Some(hub) = open_hub.filter(|hub| !named.contains(hub)) {
                        items.push(NavEntry::Note(hub));
                        in_nav.insert(hub);
                    }
                }
                NavItem::Page { page } => match site_page(page) {
                    Some(page) => items.push(NavEntry::Page(page)),
                    None => diags.push(Diagnostic::error(
                        "unknown-nav-item",
                        &cfg.file,
                        None,
                        format!(
                            "navigation item `page: {page}` names no page of the site; the pages are {}",
                            SITE_PAGES.iter().map(|page| page.key).collect::<Vec<_>>().join(", ")
                        ),
                    )),
                },
            }
        }
        nav.push((section.title.clone(), items));
    }

    // The symbols of the hubs: each hub has one, and no two have the same.
    let mut symbols: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, note) in vault.notes.iter().enumerate().filter(|(_, note)| note.kind == NoteType::Hub) {
        match note.symbol.as_deref() {
            None => diags.push(Diagnostic::warning(
                "no-symbol",
                &note.display_path,
                Some(1),
                "the hub has no symbol; give it one with `symbol:`, a short formula in LaTeX that stands for it beside its name"
                    .to_string(),
            )),
            Some(symbol) => {
                if let Some(&first) = symbols.get(symbol) {
                    diags.push(Diagnostic::error(
                        "symbol-twice",
                        &note.display_path,
                        Some(1),
                        format!(
                            "the hub [[{}]] has the symbol `{symbol}` already; a symbol tells the hubs apart, so choose another",
                            vault.notes[first].name
                        ),
                    ));
                } else {
                    symbols.insert(symbol, i);
                }
            }
        }
    }

    let pictures = pictures(vault, &rendered);
    // The notes that name an article they are about, found once for all of them.
    let about = link_prop("about");
    let mut names_a_subject = vec![false; n];
    for r in relations.iter().filter(|r| r.prop == about) {
        names_a_subject[r.from] = true;
    }
    for (i, note) in vault.notes.iter().enumerate() {
        // An article has a picture, which a reader sees before reading a word of it.
        let wanted = note.kind.is_knowledge() && note.review.as_deref() != Some("stub") && note.image.is_none();
        if wanted && pictures[i].is_none() {
            diags.push(Diagnostic::warning(
                "no-picture",
                &note.display_path,
                Some(1),
                "the article has no picture: show a figure in it with a `widget` block (the first one stands at the top of the page), name a figure with `image:`, or embed a statement whose note draws its formula in a `figure` block. `dlt figures` lists the figures".to_string(),
            ));
        }
        // A conjecture that is no longer open is settled by a result, and the wiki holds it:
        // the result says `implies` of a conjecture it proves and `contradicts` of one it refutes.
        if note.kind == NoteType::Conjecture {
            let settles = |key: &str, either_way: bool| {
                let prop = link_prop(key);
                relations.iter().any(|r| {
                    r.prop == prop
                        && ((r.to == i && vault.notes[r.from].kind == NoteType::Result)
                            || (either_way && r.from == i && vault.notes[r.to].kind == NoteType::Result))
                })
            };
            let missing = match note.status.as_deref() {
                Some("proved") if !settles("implies", false) => Some(("proved", "proves", "implies")),
                Some("refuted") if !settles("contradicts", true) => Some(("refuted", "refutes", "contradicts")),
                _ => None,
            };
            if let Some((status, verb, property)) = missing {
                diags.push(Diagnostic::warning(
                    "settled-without-result",
                    &note.display_path,
                    Some(1),
                    format!(
                        "the conjecture is `{status}` and the wiki holds no result that {verb} it: add the result as a note with the conjecture in its `{property}` property, or set `status: open` until the wiki has it"
                    ),
                ));
            }
        }
        // A statement says of a thing that it occurs or that it does not, and not both.
        for link in note.linked("shows") {
            let both = vault.resolve(&link.target).is_some_and(|shown| {
                note.linked("excludes")
                    .iter()
                    .any(|other| vault.resolve(&other.target) == Some(shown))
            });
            if both {
                diags.push(Diagnostic::error(
                    "shows-and-excludes",
                    &note.display_path,
                    Some(link.line),
                    format!(
                        "[[{}]] is under `shows` and under `excludes`: a statement says that it occurs in its setting or that it does not. If it occurs in one setting and not in another, these are two statements",
                        link.target
                    ),
                ));
            }
        }
        // A statement that was compared with its source keeps the words it was compared with.
        let readable = note
            .linked("source")
            .first()
            .and_then(|link| vault.resolve(&link.target))
            .is_some_and(|paper| vault.notes[paper].arxiv.is_some());
        if note.kind.is_statement() && note.review.as_deref() == Some("source-checked") && readable && !note.has_quote() {
            diags.push(Diagnostic::warning(
                "checked-without-quote",
                &note.display_path,
                Some(1),
                "the statement is `source-checked` and does not keep the words of its source: add the passage it was compared with in a `quote` block, or say in the pull request why the source has no one passage for it".to_string(),
            ));
        }
        // The home hub should list the note, so that hubs stay complete.
        if note.kind.is_knowledge() {
            for home in note.linked("home") {
                if let Some(hub) = vault.resolve(&home.target)
                    && vault.notes[hub].kind == NoteType::Hub
                    && !links[hub].contains(&i)
                {
                    diags.push(Diagnostic::warning(
                        "not-listed-on-home",
                        &note.display_path,
                        Some(home.line),
                        format!("the hub [[{}]] does not list this note; add it there", home.target),
                    ));
                }
            }
        }
        // A statement that names the articles it is about is listed on them, which is how
        // original work is reached: articles do not link to it.
        let listed = names_a_subject[i];
        // An entry of the catalogue is reached from the table of its family.
        let catalogued = note.family.is_some();
        if backlinks[i].is_empty()
            && !listed
            && !catalogued
            && !in_nav.contains(&i)
            && !matches!(note.kind, NoteType::Home | NoteType::Meta)
        {
            diags.push(Diagnostic::warning(
                "orphan",
                &note.display_path,
                None,
                "no other note links here".to_string(),
            ));
        }
    }

    diags.sort_by(|a, b| (&a.path, a.line, a.severity).cmp(&(&b.path, b.line, b.severity)));

    Analysis {
        rendered,
        backlinks: backlinks.into_iter().map(|s| s.into_iter().collect()).collect(),
        cites: cites.into_iter().map(|s| s.into_iter().collect()).collect(),
        links: links.into_iter().map(|s| s.into_iter().collect()).collect(),
        wanted_links: wanted_links.into_iter().map(|s| s.into_iter().collect()).collect(),
        wanted,
        relations,
        by_destination,
        embeds,
        embedded_in: embedded_in.into_iter().map(|s| s.into_iter().collect()).collect(),
        notation,
        nav,
        pictures,
        diagnostics: diags,
    }
}

/// What a hub plans a page to be: an article of a type, or a definition that is an entry of a
/// family of the catalogue.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Plan {
    kind: NoteType,
    family: Option<&'static str>,
}

impl Plan {
    /// The plan in words: "a phenomenon", "an entry of the family activation".
    fn words(self) -> String {
        match self.family {
            Some(family) => format!("an entry of the family {family}"),
            None => self.kind.with_article(),
        }
    }

    /// What a hub writes in brackets for it.
    fn key(self) -> &'static str {
        self.family.unwrap_or(self.kind.key())
    }

    /// Whether a note of this type can be the page planned.
    fn fits(self, kind: NoteType) -> bool {
        match self.family {
            Some(_) => kind == NoteType::Definition,
            None => kind.is_plannable() || kind == NoteType::Hub,
        }
    }
}

/// A line of a hub that lists a page: `- [[Name]] (type) — description`. The type and the
/// description may be missing.
#[derive(Debug, PartialEq)]
struct HubEntry {
    target: String,
    /// What the entry says the page is, as written.
    kind: Option<String>,
    gloss: String,
    /// The line in the body, counted from 0.
    line: usize,
}

fn hub_entries(body: &str) -> Vec<HubEntry> {
    let mut out = Vec::new();
    for (line, text) in body.lines().enumerate() {
        let text = text.trim_start();
        let Some(rest) = text.strip_prefix("- ").or_else(|| text.strip_prefix("* ")) else {
            continue;
        };
        let Some(rest) = rest.strip_prefix("[[") else { continue };
        let Some(end) = rest.find("]]") else { continue };
        let target = rest[..end].split(['|', '#']).next().unwrap_or("").trim();
        let mut rest = rest[end + 2..].trim_start();
        // One word in brackets straight after the link says what the page is.
        let mut kind = None;
        if let Some(inner) = rest.strip_prefix('(')
            && let Some(close) = inner.find(')')
            && !inner[..close].is_empty()
            && inner[..close].chars().all(|c| c.is_ascii_lowercase() || c == '-')
        {
            kind = Some(inner[..close].to_string());
            rest = inner[close + 1..].trim_start();
        }
        let gloss = rest.trim_start_matches(['—', '–', '-', ':']).trim();
        if !target.is_empty() {
            out.push(HubEntry {
                target: target.to_string(),
                kind,
                gloss: gloss.to_string(),
                line,
            });
        }
    }
    out
}

/// A section of a page: a heading of the second level and what stands under it.
struct Section {
    title: String,
    /// The line of the heading in the body, counted from 0.
    line: usize,
    /// Whether nothing stands under the heading but blank lines and comments.
    empty: bool,
}

fn sections(body: &str) -> Vec<Section> {
    let mut out: Vec<Section> = Vec::new();
    let mut fenced = false;
    let mut comment = false;
    for (line, text) in body.lines().enumerate() {
        let trimmed = text.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
        }
        if !fenced && let Some(title) = text.strip_prefix("## ") {
            out.push(Section {
                title: title.trim().to_string(),
                line,
                empty: true,
            });
            continue;
        }
        // What is written in a comment is a note to the author, not text of the page.
        let mut rest = trimmed;
        let mut said = false;
        loop {
            if comment {
                match rest.find("-->") {
                    Some(end) => {
                        comment = false;
                        rest = rest[end + 3..].trim();
                    }
                    None => break,
                }
            } else {
                match rest.find("<!--") {
                    Some(start) => {
                        said |= !rest[..start].trim().is_empty();
                        comment = true;
                        rest = &rest[start + 4..];
                    }
                    None => {
                        said |= !rest.is_empty();
                        break;
                    }
                }
            }
        }
        if said && let Some(section) = out.last_mut() {
            section.empty = false;
        }
    }
    out
}

/// Cycles in a directed graph, each reported once as the list of nodes on it.
fn find_cycles(edges: &[Vec<usize>]) -> Vec<Vec<usize>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        New,
        Active,
        Done,
    }
    fn visit(node: usize, edges: &[Vec<usize>], marks: &mut [Mark], trail: &mut Vec<usize>, cycles: &mut Vec<Vec<usize>>) {
        marks[node] = Mark::Active;
        trail.push(node);
        for &next in &edges[node] {
            match marks[next] {
                Mark::New => visit(next, edges, marks, trail, cycles),
                Mark::Active => {
                    let start = trail.iter().position(|&t| t == next).unwrap_or(0);
                    cycles.push(trail[start..].to_vec());
                }
                Mark::Done => {}
            }
        }
        trail.pop();
        marks[node] = Mark::Done;
    }
    let mut marks = vec![Mark::New; edges.len()];
    let mut cycles = Vec::new();
    for node in 0..edges.len() {
        if marks[node] == Mark::New {
            visit(node, edges, &mut marks, &mut Vec::new(), &mut cycles);
        }
    }
    cycles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_lines_give_names_types_and_descriptions() {
        let body = "## Section\n- [[Double descent]] — test error peaks at the interpolation threshold.\n- [[Grokking|grokking]]: late generalization.\n- plain item\n* [[Transformers]] (architecture) — attention-based models.\n- [[Bare]]\n- [[Aside]] (also known as an aside) — words.\n";
        let entry = |target: &str, kind: Option<&str>, gloss: &str, line| HubEntry {
            target: target.to_string(),
            kind: kind.map(str::to_string),
            gloss: gloss.to_string(),
            line,
        };
        assert_eq!(
            hub_entries(body),
            vec![
                entry("Double descent", None, "test error peaks at the interpolation threshold.", 1),
                entry("Grokking", None, "late generalization.", 2),
                entry("Transformers", Some("architecture"), "attention-based models.", 4),
                entry("Bare", None, "", 5),
                // Several words in brackets are part of the description.
                entry("Aside", None, "(also known as an aside) — words.", 6),
            ]
        );
    }

    #[test]
    fn sections_are_found_with_what_they_hold() {
        let body = "Lead.\n\n## One\n\nText.\n\n## Two\n\n<!-- a note\nto the author -->\n\n## Three\n<!-- note --> word\n```\n## not a heading\n```\n### Deeper\n## Four\n";
        let found: Vec<(String, usize, bool)> = sections(body).into_iter().map(|s| (s.title, s.line, s.empty)).collect();
        assert_eq!(
            found,
            vec![
                ("One".to_string(), 2, false),
                ("Two".to_string(), 6, true),
                ("Three".to_string(), 11, false),
                ("Four".to_string(), 17, true),
            ]
        );
    }

    #[test]
    fn cycles_are_found() {
        assert!(find_cycles(&[vec![1], vec![2], vec![]]).is_empty());
        assert_eq!(find_cycles(&[vec![1], vec![2], vec![0]]), vec![vec![0, 1, 2]]);
    }
}
