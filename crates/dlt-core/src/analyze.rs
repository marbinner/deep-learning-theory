//! Whole-vault analysis: render every note, build the link graph, and run the checks that
//! need more than one note (unknown links, typed properties, prerequisite cycles, orphans).

use std::collections::{BTreeMap, BTreeSet};

use crate::config::Config;
use crate::model::{Diagnostic, NoteType, Severity};
use crate::render::{Rendered, Resolved, render};
use crate::vault::{LinkRef, Note, Vault, is_valid_name, norm, slugify};

/// A page that is linked to but not written yet.
pub struct Wanted {
    pub name: String,
    pub slug: String,
    /// The one-line description given where a hub lists the page.
    pub gloss: Option<String>,
    /// Hubs that list the page. A wanted page must be listed on at least one.
    pub listed_on: Vec<usize>,
    pub linked_from: Vec<usize>,
}

pub struct Analysis {
    pub rendered: Vec<Rendered>,
    /// For each note, the notes that link to it.
    pub backlinks: Vec<Vec<usize>>,
    /// For each note, the paper notes it cites.
    pub cites: Vec<Vec<usize>>,
    /// For each note, the notes its body links to.
    pub links: Vec<Vec<usize>>,
    /// For each note, the unwritten pages its body links to.
    pub wanted_links: Vec<Vec<String>>,
    pub wanted: BTreeMap<String, Wanted>,
    /// Sidebar sections with their items resolved to notes.
    pub nav: Vec<(String, Vec<usize>)>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Analysis {
    pub fn errors(&self) -> usize {
        self.diagnostics.iter().filter(|d| d.severity == Severity::Error).count()
    }

    pub fn warnings(&self) -> usize {
        self.diagnostics.len() - self.errors()
    }
}

/// Path from a note's page back to the site root.
pub fn prefix_for(note: &Note) -> &'static str {
    if note.kind == NoteType::Home { "" } else { "../../" }
}

pub fn analyze(cfg: &Config, vault: &Vault) -> Analysis {
    let n = vault.notes.len();
    let mut diags = vault.diagnostics.clone();
    let mut rendered: Vec<Rendered> = (0..n).map(|i| render(vault, i, prefix_for(&vault.notes[i]))).collect();
    for r in &mut rendered {
        diags.append(&mut r.diagnostics);
    }

    let mut backlinks: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    let mut cites: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    let mut links: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    let mut wanted_links: Vec<BTreeSet<String>> = vec![BTreeSet::new(); n];
    let mut wanted: BTreeMap<String, Wanted> = BTreeMap::new();
    // Links to unwritten pages from outside the hubs: (note, line, normalised name, as written).
    let mut unlisted: Vec<(usize, usize, String, String)> = Vec::new();

    let mut record_missing = |from: usize, line: usize, key: &str, written: &str, wanted: &mut BTreeMap<String, Wanted>| {
        let is_hub = vault.notes[from].kind == NoteType::Hub;
        let entry = wanted.entry(key.to_string()).or_insert_with(|| Wanted {
            name: written.to_string(),
            slug: slugify(written),
            gloss: None,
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
                }
                Resolved::Missing { key, written } => {
                    wanted_links[from].insert(written.clone());
                    record_missing(from, link.line, key, written, &mut wanted);
                }
            }
        }
        // Links in typed properties.
        let fields: [(&str, &[LinkRef], Option<NoteType>); 6] = [
            ("home", &note.home, Some(NoteType::Hub)),
            ("prerequisites", &note.prerequisites, None),
            ("frameworks", &note.frameworks, Some(NoteType::Framework)),
            ("models", &note.models, Some(NoteType::Model)),
            ("architectures", &note.architectures, Some(NoteType::Architecture)),
            ("explains", &note.explains, Some(NoteType::Phenomenon)),
        ];
        for (field, refs, expected) in fields {
            for link in refs {
                match vault.resolve(&link.target) {
                    Some(to) => {
                        if to != from {
                            backlinks[to].insert(from);
                        }
                        if let Some(expected) = expected
                            && vault.notes[to].kind != expected
                        {
                            diags.push(Diagnostic::error(
                                "wrong-link-type",
                                &note.display_path,
                                Some(link.line),
                                format!(
                                    "`{field}` must point to {} notes, but [[{}]] is a {}",
                                    expected.key(),
                                    link.target,
                                    vault.notes[to].kind.key()
                                ),
                            ));
                        }
                        if to == from {
                            diags.push(Diagnostic::error(
                                "self-link",
                                &note.display_path,
                                Some(link.line),
                                format!("`{field}` lists the note itself"),
                            ));
                        }
                    }
                    None => record_missing(from, link.line, &norm(&link.target), &link.target, &mut wanted),
                }
            }
        }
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
            && !is_valid_name(&w.name)
        {
            diags.push(Diagnostic::error(
                "bad-planned-name",
                &vault.notes[hub].display_path,
                None,
                format!(
                    "the planned page [[{}]] could not be created under that name: use only ASCII letters, digits, spaces and - , ' ( )",
                    w.name
                ),
            ));
        }
    }

    // One-line descriptions of planned pages, taken from the hub lists.
    for note in vault.notes.iter().filter(|note| note.kind == NoteType::Hub) {
        for (target, gloss) in hub_glosses(&note.body) {
            if let Some(entry) = wanted.get_mut(&norm(&target))
                && entry.gloss.is_none()
            {
                entry.gloss = Some(gloss);
            }
        }
    }

    // Prerequisites must form a directed acyclic graph.
    let prereqs: Vec<Vec<usize>> = vault
        .notes
        .iter()
        .map(|note| note.prerequisites.iter().filter_map(|l| vault.resolve(&l.target)).collect())
        .collect();
    for cycle in find_cycles(&prereqs) {
        let names: Vec<&str> = cycle.iter().map(|&i| vault.notes[i].name.as_str()).collect();
        let first = &vault.notes[cycle[0]];
        diags.push(Diagnostic::error(
            "prerequisite-cycle",
            &first.display_path,
            first.prerequisites.first().map(|l| l.line),
            format!("prerequisites form a cycle: {} -> {}", names.join(" -> "), names[0]),
        ));
    }

    // Sidebar.
    let mut nav = Vec::new();
    let mut in_nav = BTreeSet::new();
    for section in &cfg.nav {
        let mut items = Vec::new();
        for item in &section.items {
            match vault.resolve(item) {
                Some(i) => {
                    items.push(i);
                    in_nav.insert(i);
                }
                None => diags.push(Diagnostic::error(
                    "unknown-nav-item",
                    &cfg.file,
                    None,
                    format!("navigation item \"{item}\" matches no note"),
                )),
            }
        }
        nav.push((section.title.clone(), items));
    }

    for (i, note) in vault.notes.iter().enumerate() {
        // The home hub should list the note, so that hubs stay complete.
        if note.kind.is_knowledge() {
            for home in &note.home {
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
        if backlinks[i].is_empty() && !in_nav.contains(&i) && !matches!(note.kind, NoteType::Home | NoteType::Meta) {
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
        nav,
        diagnostics: diags,
    }
}

/// `- [[Name]] — description` lines of a hub, as (name, description).
fn hub_glosses(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in body.lines() {
        let line = line.trim_start();
        let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) else {
            continue;
        };
        let Some(rest) = rest.strip_prefix("[[") else { continue };
        let Some(end) = rest.find("]]") else { continue };
        let target = rest[..end].split(['|', '#']).next().unwrap_or("").trim();
        let gloss = rest[end + 2..].trim_start().trim_start_matches(['—', '–', '-', ':']).trim();
        if !target.is_empty() && !gloss.is_empty() {
            out.push((target.to_string(), gloss.to_string()));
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
    fn hub_lines_give_names_and_descriptions() {
        let body = "## Section\n- [[Double descent]] — test error peaks at the interpolation threshold.\n- [[Grokking|grokking]]: late generalization.\n- plain item\n";
        assert_eq!(
            hub_glosses(body),
            vec![
                (
                    "Double descent".to_string(),
                    "test error peaks at the interpolation threshold.".to_string()
                ),
                ("Grokking".to_string(), "late generalization.".to_string()),
            ]
        );
    }

    #[test]
    fn cycles_are_found() {
        assert!(find_cycles(&[vec![1], vec![2], vec![]]).is_empty());
        assert_eq!(find_cycles(&[vec![1], vec![2], vec![0]]), vec![vec![0, 1, 2]]);
    }
}
