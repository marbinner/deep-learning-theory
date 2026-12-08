//! Whole-vault analysis: render every note, build the typed graph, and run the checks that
//! need more than one note (unknown links, typed properties, cycles, orphans).

use std::collections::{BTreeMap, BTreeSet};

use crate::bib;
use crate::config::Config;
use crate::model::{DEPENDENCY_PROPS, Diagnostic, LINK_PROPS, NoteType, Severity, link_prop};
use crate::notation::{self, Notation};
use crate::render::{LinkPart, Rendered, Resolved, render};
use crate::vault::{Note, Vault, is_valid_name, norm, slugify};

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
    /// Every typed link, sorted, without duplicates.
    pub relations: Vec<Relation>,
    /// For each note, the statements it embeds, in order of appearance.
    pub embeds: Vec<Vec<usize>>,
    /// For each statement, the notes that embed it.
    pub embedded_in: Vec<Vec<usize>>,
    /// Every declared symbol, and what each symbol means in each note.
    pub notation: Notation,
    /// Sidebar sections with their items resolved to notes.
    pub nav: Vec<(String, Vec<usize>)>,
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
/// figure in the note's own text. A statement that shows no figure takes the first figure
/// whose caption links to it: that figure illustrates the statement.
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

    /// Notes that `note` points to through the link property `key`, declared or derived.
    pub fn outgoing(&self, note: usize, key: &str) -> Vec<usize> {
        let prop = link_prop(key);
        self.relations
            .iter()
            .filter(|r| r.from == note && r.prop == prop)
            .map(|r| r.to)
            .collect()
    }

    /// Notes that point to `note` through the link property `key`.
    pub fn incoming(&self, note: usize, key: &str) -> Vec<usize> {
        let prop = link_prop(key);
        self.relations
            .iter()
            .filter(|r| r.to == note && r.prop == prop)
            .map(|r| r.from)
            .collect()
    }
}

/// Path from a note's page back to the site root.
pub fn prefix_for(note: &Note) -> &'static str {
    if note.kind == NoteType::Home { "" } else { "../../" }
}

pub fn analyze(cfg: &Config, vault: &Vault) -> Analysis {
    let n = vault.notes.len();
    let mut diags = vault.diagnostics.clone();
    // First pass: read every note for its links, embeds and formulas.
    let mut rendered: Vec<Rendered> = (0..n).map(|i| render(vault, i, prefix_for(&vault.notes[i]), None)).collect();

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
                        } else {
                            relations.insert((from, to, p), false);
                            if kind == NoteType::Paper {
                                cites[from].insert(to);
                            }
                        }
                    }
                    None => record_missing(from, link.line, &norm(&link.target), &link.target, &mut wanted),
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

    // Orderings must not loop: what to read first, what a statement rests on, what is more general.
    let orderings: [(&str, &[&str], &str); 3] = [
        ("prerequisite-cycle", &["prerequisites"], "prerequisites form a cycle"),
        (
            "dependency-cycle",
            &DEPENDENCY_PROPS,
            "these statements depend on each other in a circle (through `assumes`, `uses`, `proof-uses` or links in their text)",
        ),
        ("generalizes-cycle", &["generalizes"], "`generalizes` forms a cycle"),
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
    let mut rendered: Vec<Rendered> = (0..n)
        .map(|i| render(vault, i, prefix_for(&vault.notes[i]), Some(&notation)))
        .collect();
    for r in &mut rendered {
        diags.append(&mut r.diagnostics);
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

    let pictures = pictures(vault, &rendered);
    for (i, note) in vault.notes.iter().enumerate() {
        // An article has a picture, which a reader sees before reading a word of it.
        let wanted = note.kind.is_knowledge() && note.review.as_deref() != Some("stub") && note.image.is_none();
        if wanted && pictures[i].is_none() {
            diags.push(Diagnostic::warning(
                "no-picture",
                &note.display_path,
                Some(1),
                "the article has no picture: show a figure in it with a `widget` block (the first one stands at the top of the page), or name a figure with `image:`. `dlt figures` lists the figures".to_string(),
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
        let about = link_prop("about");
        let listed = relations.iter().any(|r| r.from == i && r.prop == about);
        if backlinks[i].is_empty() && !listed && !in_nav.contains(&i) && !matches!(note.kind, NoteType::Home | NoteType::Meta) {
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
        embeds,
        embedded_in: embedded_in.into_iter().map(|s| s.into_iter().collect()).collect(),
        notation,
        nav,
        pictures,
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
