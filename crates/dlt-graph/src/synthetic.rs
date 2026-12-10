//! A graph like the wiki's, of any size, to measure the layout and the explorer on: topics of
//! very different sizes, each with a hub, articles, statements and papers; most links inside a
//! topic and to its most linked pages, some to other topics. Everything random comes from a
//! generator with a fixed seed, so the graph of a size is always the same.

use crate::data::{Family, Graph, Group, Kind, OPEN, Relation, Tables};

/// Random numbers: SplitMix64.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ (x >> 31)
    }

    /// Uniform between 0 and 1.
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, count: usize) -> usize {
        (self.unit() * count as f64) as usize % count.max(1)
    }

    /// A place below `count`, the first places far more often than the last.
    fn skewed(&mut self, count: usize) -> usize {
        ((self.unit().powf(2.4)) * count as f64) as usize % count.max(1)
    }
}

/// Tables like the site's: the types of note, the relations in their groups, and a few
/// families of the catalogue.
pub fn tables() -> Tables {
    let kind = |key: &str, label: &str, colour: &str| Kind {
        key: key.to_string(),
        label: label.to_string(),
        colour: colour.to_string(),
    };
    let group = |key: &str, label: &str| Group {
        key: key.to_string(),
        label: label.to_string(),
    };
    let relation = |key: &str, label: &str, inverse: &str, group: usize| Relation {
        key: key.to_string(),
        label: label.to_string(),
        inverse: inverse.to_string(),
        group,
    };
    Tables {
        kinds: vec![
            kind("hub", "Hub", "hub"),
            kind("concept", "Concept", "article"),
            kind("result", "Result", "statement"),
            kind("paper", "Paper", "paper"),
            kind("definition", "Definition", "statement"),
            kind("open-problem", "Open problem", "article"),
        ],
        groups: vec![
            group("rests", "Rests on"),
            group("source", "Source"),
            group("place", "Topic"),
            group("link", "Plain links"),
        ],
        relations: vec![
            relation("uses", "Uses", "Used by", 0),
            relation("assumes", "Assumes", "Assumed by", 0),
            relation("source", "Source", "Statements from this paper", 1),
            relation("about", "About", "", 2),
            relation("home", "Part of", "", 2),
            relation("built-from", "Built from", "Used in", 0),
            relation("link", "Links to", "Linked from", 3),
        ],
        families: vec![
            Family {
                key: "activation".to_string(),
                label: "Activation functions".to_string(),
            },
            Family {
                key: "optimizer".to_string(),
                label: "Optimizers".to_string(),
            },
        ],
    }
}

const WORDS: [&str; 24] = [
    "kernel",
    "margin",
    "descent",
    "gradient",
    "feature",
    "width",
    "depth",
    "noise",
    "spectrum",
    "lottery",
    "grokking",
    "scaling",
    "attention",
    "transformer",
    "implicit",
    "bias",
    "stability",
    "edge",
    "tangent",
    "random",
    "lazy",
    "mean-field",
    "benign",
    "overfitting",
];

/// A graph of `nodes` pages and about `links` links, as the site would give it before it is
/// laid out: every page at the origin and in no community. The types and relations are those
/// of `tables` with the keys that [`tables`] uses; a key that it lacks is its first entry.
pub fn wiki_like(nodes: usize, links: usize, tables: &Tables) -> Graph {
    let mut draw = Draw(0x005e_ed0f_d17e);
    let kind = |key: &str| tables.kind(key).unwrap_or(0) as u8;
    let relation = |key: &str| tables.relation(key).unwrap_or(0) as u8;
    // Topics of sizes that fall off as a power of their rank.
    let topics = (nodes / 400).max(1);
    let shares: Vec<f64> = (0..topics).map(|t| 1.0 / (t as f64 + 1.0).powf(0.8)).collect();
    let total: f64 = shares.iter().sum();
    let mut start = vec![0usize; topics + 1];
    for t in 0..topics {
        let size = ((shares[t] / total * nodes as f64).round() as usize).max(1);
        start[t + 1] = (start[t] + size).min(nodes);
    }
    start[topics] = nodes;
    let topic_of = |i: usize| start.partition_point(|&s| s <= i) - 1;
    // In each topic, a hub first, then articles, statements and papers.
    let role = |i: usize| {
        let t = topic_of(i);
        let place = (i - start[t]) as f64 / (start[t + 1] - start[t]).max(1) as f64;
        match place {
            _ if i == start[t] => 0,
            p if p < 0.08 => 1,
            p if p < 0.63 => 2,
            _ => 3,
        }
    };
    // The pages are numbered in another order than their topics, as the notes of the wiki are.
    let mut order: Vec<usize> = (0..nodes).collect();
    for i in (1..nodes).rev() {
        let j = draw.below(i + 1);
        order.swap(i, j);
    }
    let mut seen = std::collections::HashSet::new();
    let mut ends = Vec::with_capacity(links);
    let mut relations = Vec::with_capacity(links);
    let mut tries = 0;
    while ends.len() < links && nodes > 1 && tries < 20 * links {
        tries += 1;
        let a = draw.below(nodes);
        let t = topic_of(a);
        let b = if draw.unit() < 0.82 {
            start[t] + draw.skewed(start[t + 1] - start[t])
        } else {
            let other = draw.skewed(topics);
            start[other] + draw.skewed(start[other + 1] - start[other])
        };
        if a == b || !seen.insert((a.min(b), a.max(b))) {
            continue;
        }
        let key = match (role(a), role(b)) {
            (2, 2) if draw.unit() < 0.5 => "uses",
            (2, 2) => "assumes",
            (2, 3) => "source",
            (2, 1) => "about",
            (1, 0) => "home",
            _ => "link",
        };
        ends.push((order[a] as u32, order[b] as u32));
        relations.push(relation(key));
    }
    // The graph of the site shows no page without a link: a page that drew none links to the
    // hub of its topic.
    let mut linked = vec![false; nodes];
    for &(a, b) in &ends {
        linked[a as usize] = true;
        linked[b as usize] = true;
    }
    for (i, &node) in order.iter().enumerate() {
        let hub = start[topic_of(i)];
        if !linked[node] && i != hub && nodes > 1 {
            ends.push((node as u32, order[hub] as u32));
            relations.push(relation(if role(i) == 1 { "home" } else { "link" }));
            linked[order[hub] as usize] = true;
        }
    }
    let mut graph = Graph {
        tables: tables.clone(),
        at: vec![(0.0, 0.0); nodes],
        ends,
        community: vec![0; nodes],
        heads: if nodes > 0 { vec![0] } else { Vec::new() },
        kind: vec![0; nodes],
        family: vec![0; nodes],
        flags: vec![0; nodes],
        relation: relations,
        slugs: vec![String::new(); nodes],
        labels: vec![String::new(); nodes],
    };
    for (i, &node) in order.iter().enumerate() {
        let t = topic_of(i);
        let (kind_key, name) = match role(i) {
            0 => ("hub", format!("Topic {}", t + 1)),
            1 if draw.unit() < 0.03 => ("open-problem", "Open question".to_string()),
            1 => ("concept", "Concept".to_string()),
            2 if draw.unit() < 0.3 => ("definition", "Definition".to_string()),
            2 => ("result", "Result".to_string()),
            _ => ("paper", "Paper".to_string()),
        };
        graph.kind[node] = kind(kind_key);
        if kind_key == "open-problem" {
            graph.flags[node] = OPEN;
        }
        if kind_key == "definition" && draw.unit() < 0.1 && !tables.families.is_empty() {
            graph.family[node] = 1 + draw.below(tables.families.len()) as u8;
        }
        let words = (0..2 + draw.below(3))
            .map(|_| WORDS[draw.below(WORDS.len())])
            .collect::<Vec<_>>()
            .join(" ");
        graph.labels[node] = format!("{name} on {words} {}", i - start[t]);
        graph.slugs[node] = format!("page-{node}");
    }
    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_graph_has_the_size_asked_for_and_is_the_same_every_time() {
        let graph = wiki_like(2000, 7000, &tables());
        assert_eq!(graph.nodes(), 2000);
        // As many links as asked for, and one more for each page that drew none.
        assert!((7000..7000 + 2000 / 100).contains(&graph.links()), "{} links", graph.links());
        assert_eq!(graph, wiki_like(2000, 7000, &tables()));
        // Every page has a link, and some pages have far more links than most.
        let mut degree = vec![0; 2000];
        for &(a, b) in &graph.ends {
            assert_ne!(a, b);
            degree[a as usize] += 1;
            degree[b as usize] += 1;
        }
        assert!(degree.iter().all(|&d| d > 0));
        degree.sort_unstable();
        assert!(degree[1999] > 20 * degree[1000].max(1), "{} and {}", degree[1999], degree[1000]);
        assert!(graph.labels.iter().all(|label| !label.is_empty()));
        assert!(wiki_like(0, 10, &tables()).ends.is_empty());
    }
}
