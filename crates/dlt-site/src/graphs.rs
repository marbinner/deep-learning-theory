//! The pages and the parts of pages that draw the graph of notes: the neighbourhood of one
//! page, and the whole graph with the two files that its page explores it from.

use std::collections::{BTreeMap, BTreeSet};

use maud::{Markup, PreEscaped, html};

use dlt_core::analyze::Analysis;
use dlt_core::model::{FAMILIES as CATALOGUE, LINK_PROPS, NoteType};
use dlt_core::vault::Vault;
use dlt_graph::data::{self, Graph, Tables};
use dlt_graph::draw::{self, Group, Node};
use dlt_graph::explore::Lens;
use dlt_graph::layout;

use crate::page::{Ctx, Page, view};

/// The families of notes, which the drawings tell apart by colour, with their names.
const FAMILIES: [(&str, &str); 4] = [
    ("article", "Articles"),
    ("statement", "Statements"),
    ("paper", "Papers"),
    ("hub", "Hubs and other pages"),
];

fn family(kind: NoteType) -> &'static str {
    if kind.is_statement() {
        "statement"
    } else if kind == NoteType::Paper {
        "paper"
    } else if kind.is_knowledge() {
        "article"
    } else {
        "hub"
    }
}

fn label(vault: &Vault, i: usize) -> String {
    let note = &vault.notes[i];
    if note.kind == NoteType::Paper {
        note.cite.clone()
    } else {
        note.title.clone()
    }
}

fn node(ctx: &Ctx, i: usize) -> Node {
    Node {
        label: label(ctx.vault, i),
        href: ctx.href(i),
        family: family(ctx.vault.notes[i].kind),
    }
}

fn legend() -> Markup {
    html! {
        ul.graph-legend {
            @for (key, name) in FAMILIES {
                li { span class={ "graph-key g-" (key) } {} (name) }
            }
        }
    }
}

/// How many pages a side of the neighbourhood shows at most.
const SIDE: usize = 12;

/// Groups of pages for one side of a neighbourhood: at most `SIDE` pages in all, the groups
/// in the order given, and each page under the first group that names it.
fn groups(ctx: &Ctx, centre: usize, found: Vec<(String, Vec<usize>)>) -> Vec<Group> {
    let mut seen = BTreeSet::from([centre]);
    let mut room = SIDE;
    let mut out = Vec::new();
    for (heading, notes) in found {
        let mut notes: Vec<usize> = notes.into_iter().filter(|&i| seen.insert(i)).collect();
        notes.sort_by_key(|&i| ctx.vault.notes[i].title.to_lowercase());
        if notes.is_empty() {
            continue;
        }
        let shown = notes.len().min(room);
        room -= shown;
        out.push(Group {
            heading,
            nodes: notes[..shown].iter().map(|&i| node(ctx, i)).collect(),
            more: notes.len() - shown,
        });
    }
    // A group of which nothing can be shown is left out, and counted with the one before it.
    let mut kept: Vec<Group> = Vec::new();
    for group in out {
        match kept.last_mut() {
            Some(last) if group.nodes.is_empty() => last.more += group.more,
            _ => kept.push(group),
        }
    }
    kept
}

/// The pages around note `i`: on the left those that lead to it, on the right those it leads
/// to, each under the relation that connects them.
pub fn neighbourhood(ctx: &Ctx, i: usize) -> Markup {
    // The typed relations of the page, declared or read off its text, by their property.
    let mut to: Vec<(String, Vec<usize>)> = LINK_PROPS.iter().map(|prop| (prop.label.to_string(), Vec::new())).collect();
    let mut from: Vec<(String, Vec<usize>)> = LINK_PROPS
        .iter()
        .map(|prop| (prop.inverse.unwrap_or("Linked from").to_string(), Vec::new()))
        .collect();
    for relation in &ctx.an.relations {
        if relation.from == i {
            to[relation.prop].1.push(relation.to);
        }
        // A relation whose other direction has no name counts as a plain link.
        if relation.to == i && LINK_PROPS[relation.prop].inverse.is_some() {
            from[relation.prop].1.push(relation.from);
        }
    }
    from.retain(|(heading, _)| heading != "Linked from");
    to.push(("Links to".to_string(), ctx.an.links[i].clone()));
    from.push(("Linked from".to_string(), ctx.an.backlinks[i].clone()));
    let (left, right) = (groups(ctx, i, from), groups(ctx, i, to));
    if left.is_empty() && right.is_empty() {
        return html! {};
    }
    html! {
        section.neighbourhood {
            h2 #neighbourhood { "Neighbourhood" }
            div.graph-scroll { (PreEscaped(draw::neighbourhood(&node(ctx, i).label, &left, &right))) }
            p.graph-note {
                "Pages that lead here are on the left, and pages that this one leads to are on the right. "
                a href={ (ctx.prefix) "graph/?at=" (ctx.vault.notes[i].slug) } { "Show this page in the whole graph" }
                "."
            }
            (legend())
        }
    }
}

// ---- The whole graph ----------------------------------------------------------------------------

/// The groups of relations that the graph colours alike and lets the reader leave out
/// together, with the relations in each. Where two pages stand in more than one relation, the
/// graph draws one line, for the relation that comes first here.
pub const GROUPS: [(&str, &str, &[&str]); 9] = [
    ("rests", "Assumes or uses", &["assumes", "uses", "proof-uses"]),
    ("logic", "Implies or generalizes", &["implies", "generalizes"]),
    ("evidence", "Supports or contradicts", &["supports", "contradicts"]),
    (
        "claims",
        "Shows, excludes, measures or explains",
        &["shows", "excludes", "quantity", "explains"],
    ),
    ("source", "Comes from a paper", &["source"]),
    (
        "setting",
        "Model, architecture or framework",
        &["models", "architectures", "frameworks"],
    ),
    ("catalogue", "Variant of or built from", &["variant-of", "built-from"]),
    ("place", "Topic, subject or prerequisite", &["home", "about", "prerequisites"]),
    ("link", "Plain links", &["link"]),
];

/// What the numbers of the graph's data stand for: every type of note, the typed relations in
/// the order of their groups and then the plain link, and the families of the catalogue.
pub fn tables() -> Tables {
    let kinds = NoteType::ALL
        .iter()
        .map(|&kind| data::Kind {
            key: kind.key().to_string(),
            label: kind.plural().to_string(),
            colour: family(kind).to_string(),
        })
        .collect();
    let groups = GROUPS
        .iter()
        .map(|&(key, label, _)| data::Group {
            key: key.to_string(),
            label: label.to_string(),
        })
        .collect();
    let mut relations = Vec::new();
    for (g, &(_, _, keys)) in GROUPS.iter().enumerate() {
        for &key in keys {
            let (label, inverse) = match LINK_PROPS.iter().find(|prop| prop.key == key) {
                Some(prop) => (prop.label.to_string(), prop.inverse.unwrap_or("").to_string()),
                None => ("Links to".to_string(), "Linked from".to_string()),
            };
            relations.push(data::Relation {
                key: key.to_string(),
                label,
                inverse,
                group: g,
            });
        }
    }
    let families = CATALOGUE
        .iter()
        .map(|family| data::Family {
            key: family.key.to_string(),
            label: family.label.to_string(),
        })
        .collect();
    Tables {
        kinds,
        groups,
        relations,
        families,
    }
}

/// The whole graph as it is drawn: every page except the pages about the wiki itself and the
/// pages without a link, one line for each pair of linked pages, laid out, with the
/// communities it falls into.
pub struct Whole {
    /// The notes that are shown, in the order of the nodes.
    pub shown: Vec<usize>,
    pub graph: Graph,
}

impl Whole {
    pub fn of(vault: &Vault, an: &Analysis) -> Whole {
        let tables = tables();
        let rank = |key: &str| tables.relation(key).unwrap_or(tables.relations.len() - 1);
        let about_content = |i: usize| vault.notes[i].kind != NoteType::Meta;
        // For each pair of pages, the relation that comes first, from the note that declares
        // it to the other.
        let mut pairs: BTreeMap<(usize, usize), (usize, usize, usize)> = BTreeMap::new();
        let mut add = |from: usize, to: usize, relation: usize| {
            if from == to || !about_content(from) || !about_content(to) {
                return;
            }
            let pair = (from.min(to), from.max(to));
            let entry = pairs.entry(pair).or_insert((relation, from, to));
            if relation < entry.0 {
                *entry = (relation, from, to);
            }
        };
        for relation in &an.relations {
            add(relation.from, relation.to, rank(LINK_PROPS[relation.prop].key));
        }
        let plain = rank("link");
        for (from, targets) in an.links.iter().enumerate() {
            for &to in targets {
                add(from, to, plain);
            }
        }
        let mut shown: Vec<usize> = pairs.keys().flat_map(|&(a, b)| [a, b]).collect();
        shown.sort_unstable();
        shown.dedup();
        let mut position = vec![0u32; vault.notes.len()];
        for (place, &i) in shown.iter().enumerate() {
            position[i] = place as u32;
        }
        let note = |place: usize| &vault.notes[shown[place]];
        let n = shown.len();
        // The places are made by the layout; until then each page has one.
        let mut graph = Graph {
            at: vec![(0.0, 0.0); n],
            ends: pairs.values().map(|&(_, from, to)| (position[from], position[to])).collect(),
            relation: pairs.values().map(|&(relation, _, _)| relation as u8).collect(),
            kind: (0..n)
                .map(|p| NoteType::ALL.iter().position(|&kind| kind == note(p).kind).unwrap_or(0) as u8)
                .collect(),
            family: (0..n)
                .map(|p| {
                    note(p)
                        .family
                        .and_then(|family| CATALOGUE.iter().position(|f| f.key == family.key))
                        .map_or(0, |f| f as u8 + 1)
                })
                .collect(),
            flags: (0..n)
                .map(|p| {
                    let open = match note(p).kind {
                        NoteType::OpenProblem => true,
                        NoteType::Conjecture => note(p).status.as_deref() == Some("open"),
                        _ => false,
                    };
                    if open { data::OPEN } else { 0 }
                })
                .collect(),
            slugs: (0..n)
                .map(|p| {
                    if note(p).kind == NoteType::Home {
                        String::new()
                    } else {
                        note(p).slug.clone()
                    }
                })
                .collect(),
            labels: shown.iter().map(|&i| label(vault, i)).collect(),
            tables,
            ..Graph::default()
        };
        // A community is named by its most central article or hub.
        let may: Vec<bool> = (0..n)
            .map(|p| note(p).kind.is_knowledge() || note(p).kind == NoteType::Hub)
            .collect();
        layout::finish(&mut graph, &may);
        Whole { shown, graph }
    }
}

/// The whole graph as a small picture, for a page that links to it.
pub fn sketch(ctx: &Ctx) -> Markup {
    PreEscaped(draw::sketch(&ctx.graph.graph, draw::SKETCHED_SMALL))
}

/// The colours of the small picture as a file of its own, which the stylesheet of the site does
/// not reach: those of the stylesheet, for the light scheme and the dark one.
const SKETCH_STYLE: &str = "<style>.gs-links{fill:none;stroke:#c8ccd1;stroke-width:1.5px}\
circle,.g-hub{fill:#868c94}.g-article{fill:#257de0}.g-statement{fill:#f47230}.g-paper{fill:#00b894}\
@media (prefers-color-scheme:dark){.gs-links{stroke:#40464d}circle,.g-hub{fill:#7f868e}\
.g-article{fill:#338ced}.g-statement{fill:#e76624}.g-paper{fill:#00a888}}</style>";

/// The whole graph as a small picture in a file, for the page of the graph where it cannot be
/// explored.
pub fn sketch_file(graph: &Graph) -> String {
    let drawn = draw::sketch(graph, draw::SKETCHED);
    let body = drawn.strip_prefix("<svg ").unwrap_or(&drawn);
    let (attributes, rest) = body.split_once('>').unwrap_or((body, ""));
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" {attributes}>{SKETCH_STYLE}{rest}")
}

/// The lenses, in the order of [`Lens::ALL`], with what each shows.
fn lens_options() -> Markup {
    html! {
        @for (k, lens) in Lens::ALL.iter().enumerate() {
            option value=(k) data-key=(lens.key()) { (lens.label()) }
        }
    }
}

/// The whole graph, over the whole window. The page's script draws it with WebGL from the two
/// files beside the page, with the module of the site; without them, it shows the small
/// picture and leads to the list of all pages.
pub fn graph_page(ctx: &Ctx) -> String {
    let graph = &ctx.graph.graph;
    let tables = &graph.tables;
    let stamp = ctx.stamp;
    // What the reader can leave out: the types and the groups of relations that occur.
    let kinds: BTreeSet<usize> = graph.kind.iter().map(|&k| k as usize).collect();
    let groups: BTreeSet<usize> = graph.relation.iter().map(|&r| tables.relations[r as usize].group).collect();
    let (n, m) = (graph.nodes(), graph.links());
    let summary = "Every page of the wiki and every link between two pages.";
    let main = html! {
        main #content .gx-main {
            h1.gx-title { "Graph" " " span.count { (n) " pages, " (m) " links" } }
            // The page's script draws the graph on the first canvas and the names of pages on
            // the second, and puts a link over the page that is pointed at.
            a.skip href="../all/" { "The list of all pages, to read without the graph" }
            div.gx-frame data-numbers={ "graph.bin?v=" (stamp) } data-names={ "names.txt?v=" (stamp) } {
                canvas.gx tabindex="0" role="img" aria-roledescription="graph" aria-describedby="gx-said" aria-label={
                    "The graph of all pages: " (n) " pages and " (m) " links between them. "
                    "The field “Find a page” selects a page, and a panel then lists the pages it is linked with. "
                    "With a page selected, the arrow keys walk to a linked page and Enter opens it."
                } {}
                canvas.gx-names aria-hidden="true" {}
            }
            // Where the graph cannot be explored: the small picture, which the script fetches
            // only then, and the way to the list of all pages.
            div.gx-still hidden data-picture={ "sketch.svg?v=" (stamp) } {
                div.gx-plain {
                    (legend())
                    p {
                        "Each dot is a page, larger the more links it has. Your browser cannot show the graph to be explored, "
                        "which needs WebGL 2 and WebAssembly; "
                        a href="../all/" { "the list of all pages" } " needs neither."
                    }
                }
            }
            noscript {
                div.gx-still {
                    img src={ "sketch.svg?v=" (stamp) } alt="The graph of all pages as a small picture";
                    div.gx-plain {
                        (legend())
                        p {
                            "Each dot is a page, larger the more links it has. Exploring the graph needs JavaScript; "
                            a href="../all/" { "the list of all pages" } " needs none."
                        }
                    }
                }
            }
            form.gx-tools hidden {
                div.gx-search {
                    input #gx-find type="search" placeholder="Find a page" aria-label="Find a page in the graph" autocomplete="off";
                    ul #gx-results hidden {}
                }
                div.gx-choices {
                    label {
                        span { "Show" }
                        select name="lens" aria-label="What to show" { (lens_options()) }
                    }
                    label title="How many steps from the selected page count as near it" {
                        span { "Steps" }
                        select name="depth" aria-label="How many steps from the selected page stand out" {
                            @for depth in 1..=4 { option value=(depth) { (depth) } }
                        }
                    }
                }
                details.gx-filters {
                    summary { "Pages and links" }
                    fieldset.gx-kinds {
                        legend { "Pages" }
                        @for &k in &kinds {
                            label { input type="checkbox" name="kind" value=(k) checked; span class={ "graph-key g-" (tables.kinds[k].colour) } {} (tables.kinds[k].label) }
                        }
                    }
                    fieldset.gx-groups {
                        legend { "Links" }
                        @for &g in &groups {
                            label { input type="checkbox" name="group" value=(g) checked; span class={ "graph-line gr-" (tables.groups[g].key) } {} (tables.groups[g].label) }
                        }
                    }
                }
            }
            div.gx-zoom hidden {
                button type="button" data-zoom="in" aria-label="Zoom in" title="Zoom in (+)" { "+" }
                button type="button" data-zoom="out" aria-label="Zoom out" title="Zoom out (−)" { "−" }
                button type="button" data-zoom="fit" title="Show the whole graph (0)" { "Show all" }
            }
            aside.gx-panel hidden aria-label="The page that is selected" {}
            p.gx-hint hidden {
                "Drag to move, scroll to zoom. Click a page to see what it is linked with, and a region to go into it; "
                "drag a page to move it and its neighbours."
            }
            p #gx-said .sr-only aria-live="polite" {}
        }
    };
    let tools = html! {
        a href="../graph.json" { "Data" }
    };
    view(ctx, &Page::of("Graph", summary, "graph/"), ("../", "Back to the wiki"), tools, main)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_relation_has_a_group_and_a_colour() {
        let tables = tables();
        for prop in &LINK_PROPS {
            assert!(tables.relation(prop.key).is_some(), "`{}` is in no group of the graph", prop.key);
        }
        assert_eq!(tables.relations.len(), LINK_PROPS.len() + 1);
        assert_eq!(tables.relations.last().map(|r| r.key.as_str()), Some("link"));
        assert_eq!(tables.kinds.len(), NoteType::ALL.len());
        // The stylesheet has a colour for every group.
        let style = include_str!("../assets/style.css");
        for (key, _, _) in GROUPS {
            assert!(style.contains(&format!(".gr-{key}")), "no colour for the group `{key}`");
        }
    }

    #[test]
    fn the_small_picture_in_a_file_has_its_own_colours_and_they_are_the_sites() {
        let mut graph = dlt_graph::synthetic::wiki_like(60, 120, &tables());
        dlt_graph::layout::finish(&mut graph, &[true; 60]);
        let file = sketch_file(&graph);
        assert!(
            file.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"gs\" viewBox="),
            "{}",
            &file[..80]
        );
        assert!(file.contains("<style>") && file.ends_with("</svg>"));
        let style = include_str!("../assets/style.css").to_lowercase();
        for colour in SKETCH_STYLE.split('#').skip(1).map(|rest| &rest[..6]) {
            assert!(style.contains(&format!("#{colour}")), "#{colour} is not a colour of the stylesheet");
        }
    }
}
