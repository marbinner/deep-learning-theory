//! The pages and the parts of pages that draw the graph of notes: the neighbourhood of one
//! page, the whole graph, and the map of dependencies between statements.

use std::collections::BTreeSet;

use maud::{Markup, PreEscaped, html};

use dlt_core::model::{DEPENDENCY_PROPS, LINK_PROPS, NoteType, REVIEW_VALUES, link_prop};
use dlt_graph::draw::{self, Group, Link, Node};
use dlt_graph::force::Simulation;
use dlt_graph::layered;

use crate::page::{Ctx, layout};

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

fn node(ctx: &Ctx, i: usize) -> Node {
    let note = &ctx.vault.notes[i];
    Node {
        label: if note.kind == NoteType::Paper {
            note.cite.clone()
        } else {
            note.title.clone()
        },
        href: ctx.href(i),
        family: family(note.kind),
        data: Vec::new(),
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

/// The topics of every note: the hubs that it names as its home. A hub is its own topic. A
/// note that names none, such as a statement or a paper, has the topics of the notes that
/// link to it.
fn topics(ctx: &Ctx) -> Vec<Vec<usize>> {
    let notes = &ctx.vault.notes;
    let mut topics: Vec<Vec<usize>> = notes
        .iter()
        .enumerate()
        .map(|(i, note)| match note.kind {
            NoteType::Hub => vec![i],
            _ => note
                .linked("home")
                .iter()
                .filter_map(|link| ctx.vault.resolve(&link.target))
                .collect(),
        })
        .collect();
    // Passed on along the links, a few steps at most: from an article to the theorem that it
    // shows, and from the theorem to its assumptions and its source.
    for _ in 0..3 {
        let before = topics.clone();
        for i in 0..notes.len() {
            if !before[i].is_empty() || matches!(notes[i].kind, NoteType::Home | NoteType::Meta) {
                continue;
            }
            let mut found: Vec<usize> = ctx.an.backlinks[i].iter().flat_map(|&from| before[from].iter().copied()).collect();
            found.sort_unstable();
            found.dedup();
            topics[i] = found;
        }
    }
    topics
}

/// The whole graph: every page except the pages about the wiki itself, and every link.
pub fn graph_page(ctx: &Ctx) -> String {
    // One link for each pair of pages. A typed relation names it; otherwise it is a plain
    // link. The pages about the wiki itself are left out, and so is a page without any link.
    let about_content = |i: usize| ctx.vault.notes[i].kind != NoteType::Meta;
    let mut seen = BTreeSet::new();
    let mut pairs: Vec<(usize, usize, &str)> = Vec::new();
    let mut add = |from: usize, to: usize, kind: &'static str| {
        if from != to && about_content(from) && about_content(to) && seen.insert((from.min(to), from.max(to))) {
            pairs.push((from, to, kind));
        }
    };
    for relation in &ctx.an.relations {
        add(relation.from, relation.to, LINK_PROPS[relation.prop].key);
    }
    for (from, targets) in ctx.an.links.iter().enumerate() {
        for &to in targets {
            add(from, to, "link");
        }
    }
    let mut shown: Vec<usize> = pairs.iter().flat_map(|&(from, to, _)| [from, to]).collect();
    shown.sort_unstable();
    shown.dedup();
    let mut position = vec![0; ctx.vault.notes.len()];
    for (place, &i) in shown.iter().enumerate() {
        position[i] = place;
    }
    let topics = topics(ctx);
    let nodes: Vec<Node> = shown
        .iter()
        .map(|&i| {
            let slugs: Vec<&str> = topics[i].iter().map(|&hub| ctx.vault.notes[hub].slug.as_str()).collect();
            let review = ctx.vault.notes[i].review.clone().unwrap_or_default();
            Node {
                data: vec![("topic", slugs.join(" ")), ("review", review)],
                ..node(ctx, i)
            }
        })
        .collect();
    // What the reader can narrow the graph to: the topics and the review states that occur.
    let hubs: BTreeSet<usize> = shown.iter().flat_map(|&i| topics[i].iter().copied()).collect();
    let mut hubs: Vec<usize> = hubs.into_iter().collect();
    hubs.sort_by_key(|&hub| ctx.vault.notes[hub].title.to_lowercase());
    let states: Vec<(&str, &str)> = REVIEW_VALUES
        .into_iter()
        .filter(|(key, _)| shown.iter().any(|&i| ctx.vault.notes[i].review.as_deref() == Some(key)))
        .collect();
    let links: Vec<Link> = pairs
        .into_iter()
        .map(|(from, to, kind)| Link {
            from: position[from],
            to: position[to],
            kind: kind.to_string(),
        })
        .collect();
    let ends: Vec<(usize, usize)> = links.iter().map(|link| (link.from, link.to)).collect();
    let mut simulation = Simulation::new(nodes.len(), &ends);
    simulation.settle();
    let summary = "Every page of the wiki and every link between two pages.";
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Graph" }
                p.page-summary { (summary) }
            }
            div.body {
                div.gx-box {
                    form.gx-bar hidden {
                        input #gx-find type="search" placeholder="Find a page" aria-label="Find a page in the graph";
                        @for (key, name) in FAMILIES {
                            label { input type="checkbox" name=(key) checked; span class={ "graph-key g-" (key) } {} (name) }
                        }
                        @if hubs.len() > 1 {
                            select name="topic" aria-label="Show one topic" {
                                option value="" { "All topics" }
                                @for &hub in &hubs { option value=(ctx.vault.notes[hub].slug) { (ctx.vault.notes[hub].title) } }
                            }
                        }
                        @if states.len() > 1 {
                            select name="review" aria-label="Show the pages in one state of review" {
                                option value="" { "Checked or not" }
                                @for (key, label) in &states { option value=(key) { (label) } }
                            }
                        }
                        span.gx-zoom {
                            button type="button" data-zoom="in" aria-label="Zoom in" { "+" }
                            button type="button" data-zoom="out" aria-label="Zoom out" { "−" }
                            button type="button" data-zoom="fit" { "Show all" }
                            button type="button" data-zoom="wide" aria-pressed="false" { "Full window" }
                        }
                    }
                    div.gx-frame { (PreEscaped(draw::explorer(&nodes, &links, &simulation.at))) }
                }
                p.graph-note {
                    "Each dot is a page that is linked with another, larger the more links it has. Click a page to open it. "
                    "Drag the background to move, and a page to rearrange the graph around it. "
                    "Zoom with the buttons, or with the wheel while the Ctrl key is held. "
                    "A name for which there is no room appears when the page is pointed at or the graph is enlarged."
                }
                noscript { (legend()) }
                p { "The same graph as data: " a href="../graph.json" { "graph.json" } ". The statements alone, ordered by what depends on what: the " a href="../map/" { "map of statements" } "." }
            }
        }
    };
    layout(ctx, "Graph", summary, main)
}

/// The statements in layers, each to the right of everything that it depends on.
pub fn map_page(ctx: &Ctx) -> String {
    let shown: Vec<usize> = (0..ctx.vault.notes.len())
        .filter(|&i| ctx.vault.notes[i].kind.is_statement())
        .collect();
    let mut position: Vec<Option<usize>> = vec![None; ctx.vault.notes.len()];
    for (place, &i) in shown.iter().enumerate() {
        position[i] = Some(place);
    }
    // The relations that say that one statement depends on another, and whether the note
    // that declares the relation is the one that depends.
    let mut kinds: Vec<(usize, &str, bool)> = DEPENDENCY_PROPS.iter().map(|&key| (link_prop(key), key, true)).collect();
    kinds.push((link_prop("implies"), "implies", false));
    let mut seen = BTreeSet::new();
    let mut links: Vec<Link> = Vec::new();
    for relation in &ctx.an.relations {
        let Some(&(_, key, forward)) = kinds.iter().find(|kind| kind.0 == relation.prop) else {
            continue;
        };
        if let (Some(a), Some(b)) = (position[relation.from], position[relation.to]) {
            let (from, to) = if forward { (a, b) } else { (b, a) };
            if from != to && seen.insert((from, to)) {
                links.push(Link {
                    from,
                    to,
                    kind: key.to_string(),
                });
            }
        }
    }
    let nodes: Vec<Node> = shown
        .iter()
        .map(|&i| {
            let note = &ctx.vault.notes[i];
            Node {
                label: note.title.clone(),
                href: ctx.href(i),
                family: note.kind.key(),
                data: Vec::new(),
            }
        })
        .collect();
    let depends: Vec<(usize, usize)> = links.iter().map(|link| (link.from, link.to)).collect();
    let rows = layered::layers(nodes.len(), &depends);
    let summary = "Every definition, assumption, result and conjecture, to the right of what it depends on.";
    let main = html! {
        article {
            header.page-head {
                h1.page-title { "Map of statements" }
                p.page-summary { (summary) }
            }
            div.body {
                p {
                    "A line joins a statement to one that it assumes, uses, uses in its proof or follows from; "
                    "the dot is at the statement that depends on the other. Statements in the first column depend on no other statement."
                }
                ul.graph-legend {
                    @for kind in [NoteType::Definition, NoteType::Assumption, NoteType::Result, NoteType::Conjecture] {
                        li { span class={ "graph-key g-" (kind.key()) } {} (kind.plural()) }
                    }
                }
                div.graph-scroll { (PreEscaped(draw::map(&nodes, &links, &rows))) }
                p { "All pages and all links, not only statements and their dependencies: the " a href="../graph/" { "graph" } "." }
            }
        }
    };
    layout(ctx, "Map of statements", summary, main)
}
