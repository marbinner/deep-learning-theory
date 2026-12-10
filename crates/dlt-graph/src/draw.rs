//! The drawings of the graph, as SVG without any script, and the graph of all pages as data
//! for the page's script to draw. Colours and type come from the site's stylesheet through
//! class names. Every node is a link to its page.

use std::fmt::Write as _;

use crate::layered::Slot;

pub struct Node {
    pub label: String,
    /// The address of the page, from the page that shows the drawing.
    pub href: String,
    /// The family of the note, which decides the colour: `article`, `statement`, `paper` or `hub`.
    pub family: &'static str,
    /// What else the page's script may ask about the node, as names and values: each becomes
    /// a `data-` attribute of the node in the whole graph.
    pub data: Vec<(&'static str, String)>,
}

pub struct Link {
    pub from: usize,
    pub to: usize,
    /// What kind of link it is: the key of a typed relation, or `link`.
    pub kind: String,
}

fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// A coordinate to a tenth of a pixel.
fn px(value: f64) -> String {
    let text = format!("{:.1}", value);
    text.strip_suffix(".0").unwrap_or(&text).to_string()
}

/// The text cut to `width` characters, with a sign that something is missing.
pub fn clip(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    let cut: String = text.chars().take(width.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

/// The text broken into at most `lines` lines of at most `width` characters, at spaces where
/// there are any.
pub fn wrap(text: &str, width: usize, lines: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match out.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    if out.len() > lines {
        let rest = out.split_off(lines - 1).join(" ");
        out.push(rest);
    }
    out.into_iter().map(|line| clip(&line, width)).collect()
}

// ---- The explorer: the whole graph, laid out by the force simulation --------------------------

/// The radius of a node with the given number of links.
fn radius(links: usize) -> f64 {
    4.0 + 1.6 * (links as f64).sqrt()
}

/// A text as a JSON string that may stand inside a `script` element of a page.
fn json(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            // No end of the `script` element and no start of a comment inside the data.
            '<' => out.push_str("\\u003c"),
            c if (c as u32) < 0x20 || c == '\u{2028}' || c == '\u{2029}' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The whole graph with its nodes at the given places, as JSON for the page's script, which
/// draws it on a canvas: thousands of pages and links are too many to be elements of the
/// page, each of which the browser would style and lay out again whenever the view moves.
///
/// `box` is the part of the plane that holds every node, as left, top, width and height.
/// `families` and `fields` name what the nodes give by position. A node is its place, the
/// position of its family in `families`, its name, the address of its page, and one text for
/// each of `fields` (the names of its `data`). `links` holds the two ends of every link, one
/// after the other, as positions in `nodes`.
pub fn explorer(nodes: &[Node], links: &[Link], at: &[(f64, f64)]) -> String {
    let pad = 70.0;
    let (mut left, mut top, mut right, mut bottom) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(x, y) in at {
        (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
    }
    if at.is_empty() {
        (left, top, right, bottom) = (0.0, 0.0, 0.0, 0.0);
    }
    let mut families: Vec<&str> = Vec::new();
    for node in nodes {
        if !families.contains(&node.family) {
            families.push(node.family);
        }
    }
    let fields: Vec<&str> = nodes
        .first()
        .map(|node| node.data.iter().map(|(name, _)| *name).collect())
        .unwrap_or_default();
    let list = |texts: &[&str]| texts.iter().map(|text| json(text)).collect::<Vec<_>>().join(",");
    let mut out = String::new();
    let _ = write!(
        out,
        "{{\"box\":[{},{},{},{}],\"families\":[{}],\"fields\":[{}],\"nodes\":[",
        px(left - pad),
        px(top - pad),
        px(right - left + 2.0 * pad),
        px(bottom - top + 2.0 * pad),
        list(&families),
        list(&fields)
    );
    for (i, node) in nodes.iter().enumerate() {
        let family = families.iter().position(|&family| family == node.family).unwrap_or(0);
        let _ = write!(
            out,
            "{}[{},{},{family},{},{}",
            if i == 0 { "" } else { "," },
            px(at[i].0),
            px(at[i].1),
            json(&node.label),
            json(&node.href)
        );
        for name in &fields {
            let value = node
                .data
                .iter()
                .find(|(key, _)| key == name)
                .map_or("", |(_, value)| value.as_str());
            let _ = write!(out, ",{}", json(value));
        }
        out.push(']');
    }
    out.push_str("],\"links\":[");
    for (k, link) in links.iter().enumerate() {
        let _ = write!(out, "{}{},{}", if k == 0 { "" } else { "," }, link.from, link.to);
    }
    out.push_str("]}");
    out
}

/// The whole graph as a small picture without names: a dot for each page and a line for each
/// link. It stands for the graph where a page links to it.
pub fn sketch(nodes: &[Node], links: &[Link], at: &[(f64, f64)]) -> String {
    let mut degree = vec![0usize; nodes.len()];
    for link in links {
        degree[link.from] += 1;
        degree[link.to] += 1;
    }
    let pad = 24.0;
    let (mut left, mut top, mut right, mut bottom) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(x, y) in at {
        (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
    }
    if at.is_empty() {
        (left, top, right, bottom) = (0.0, 0.0, 0.0, 0.0);
    }
    let mut out = String::new();
    let _ = write!(
        out,
        "<svg class=\"gs\" viewBox=\"{} {} {} {}\" aria-hidden=\"true\"><path class=\"gs-links\" d=\"",
        px(left - pad),
        px(top - pad),
        px(right - left + 2.0 * pad),
        px(bottom - top + 2.0 * pad)
    );
    for link in links {
        let (a, b) = (at[link.from], at[link.to]);
        let _ = write!(out, "M{} {}L{} {}", px(a.0), px(a.1), px(b.0), px(b.1));
    }
    out.push_str("\"/>");
    for (i, node) in nodes.iter().enumerate() {
        let _ = write!(
            out,
            "<circle class=\"g-{}\" cx=\"{}\" cy=\"{}\" r=\"{}\"/>",
            node.family,
            px(at[i].0),
            px(at[i].1),
            px(radius(degree[i]) + 1.0)
        );
    }
    out.push_str("</svg>");
    out
}

// ---- The neighbourhood of one page ------------------------------------------------------------

/// Pages that stand in one relation to the page in the middle.
pub struct Group {
    pub heading: String,
    pub nodes: Vec<Node>,
    /// How many more there are than are shown.
    pub more: usize,
}

/// One page with what leads to it on the left and what it leads to on the right.
pub fn neighbourhood(centre: &str, left: &[Group], right: &[Group]) -> String {
    const WIDTH: f64 = 760.0;
    const ROW: f64 = 21.0;
    const GAP: f64 = 9.0;
    const BOX: f64 = 150.0;
    let height_of = |groups: &[Group]| -> f64 {
        groups
            .iter()
            .map(|group| ROW * (1 + group.nodes.len() + usize::from(group.more > 0)) as f64 + GAP)
            .sum::<f64>()
            - if groups.is_empty() { 0.0 } else { GAP }
    };
    let lines = wrap(centre, 20, 4);
    let box_height = 16.0 * lines.len() as f64 + 18.0;
    let inner = height_of(left).max(height_of(right)).max(box_height);
    let height = inner + 24.0;
    let middle = height / 2.0;
    let (box_left, box_right) = ((WIDTH - BOX) / 2.0, (WIDTH + BOX) / 2.0);

    let mut out = String::new();
    let _ = write!(
        out,
        "<svg class=\"nb\" viewBox=\"0 0 {WIDTH} {h}\" width=\"{WIDTH}\" height=\"{h}\" role=\"group\" aria-label=\"The pages around {name}\">",
        h = px(height),
        name = esc(centre)
    );
    let mut curves = String::new();
    let mut words = String::new();
    for (groups, on_left) in [(left, true), (right, false)] {
        // The dots of a side, 40 pixels from the box in the middle; the names beyond them.
        let dot = if on_left { box_left - 62.0 } else { box_right + 62.0 };
        let (text, anchor) = if on_left { (dot - 10.0, "end") } else { (dot + 10.0, "start") };
        let edge = if on_left { box_left } else { box_right };
        let total: usize = groups.iter().map(|group| group.nodes.len()).sum();
        let mut y = middle - height_of(groups) / 2.0;
        let mut seen = 0;
        for group in groups {
            let _ = write!(
                words,
                "<text class=\"nb-heading\" x=\"{}\" y=\"{}\" text-anchor=\"{anchor}\">{}</text>",
                px(text),
                px(y + 14.0),
                esc(&group.heading)
            );
            y += ROW;
            for node in &group.nodes {
                let centre_y = y + ROW / 2.0;
                // The links of a side meet the box spread over its height, in their order.
                let share = if total > 1 { seen as f64 / (total - 1) as f64 - 0.5 } else { 0.0 };
                let meet = middle + share * (box_height - 14.0);
                let bend = (dot + edge) / 2.0;
                let _ = write!(
                    curves,
                    "<path d=\"M{} {}C{} {} {} {} {} {}\"/>",
                    px(dot),
                    px(centre_y),
                    px(bend),
                    px(centre_y),
                    px(bend),
                    px(meet),
                    px(edge),
                    px(meet)
                );
                let _ = write!(
                    words,
                    "<a class=\"wikilink gn g-{}\" href=\"{}\"><circle cx=\"{}\" cy=\"{}\" r=\"4.5\"/><text x=\"{}\" y=\"{}\" text-anchor=\"{anchor}\">{}</text></a>",
                    node.family,
                    esc(&node.href),
                    px(dot),
                    px(centre_y),
                    px(text),
                    px(centre_y + 4.0),
                    esc(&clip(&node.label, 38))
                );
                seen += 1;
                y += ROW;
            }
            if group.more > 0 {
                let _ = write!(
                    words,
                    "<text class=\"nb-more\" x=\"{}\" y=\"{}\" text-anchor=\"{anchor}\">and {} more</text>",
                    px(text),
                    px(y + 14.0),
                    group.more
                );
                y += ROW;
            }
            y += GAP;
        }
    }
    let _ = write!(out, "<g class=\"nb-links\">{curves}</g>{words}");
    let _ = write!(
        out,
        "<rect class=\"nb-centre\" x=\"{}\" y=\"{}\" width=\"{BOX}\" height=\"{}\" rx=\"3\"/><text class=\"nb-title\" text-anchor=\"middle\">",
        px(box_left),
        px(middle - box_height / 2.0),
        px(box_height)
    );
    for (i, line) in lines.iter().enumerate() {
        let _ = write!(
            out,
            "<tspan x=\"{}\" y=\"{}\">{}</tspan>",
            px(WIDTH / 2.0),
            px(middle - box_height / 2.0 + 22.0 + 16.0 * i as f64),
            esc(line)
        );
    }
    out.push_str("</text></svg>");
    out
}

// ---- The map of dependencies ------------------------------------------------------------------

/// Statements in layers from left to right: each lies to the right of everything it depends
/// on. Every link runs from a statement to one that it depends on, and `rows` are the layers
/// that `layered::layers` returns for those links.
pub fn map(nodes: &[Node], links: &[Link], rows: &[Vec<Slot>]) -> String {
    const BOX: (f64, f64) = (210.0, 58.0);
    const COLUMN: f64 = BOX.0 + 96.0;
    /// The height that a passing link takes in a layer, and the space between two slots.
    const BEND: f64 = 8.0;
    const GAP: f64 = 12.0;
    let tall = |slot: &Slot| if matches!(slot, Slot::Node(_)) { BOX.1 } else { BEND };
    let heights: Vec<f64> = rows
        .iter()
        .map(|row| row.iter().map(tall).sum::<f64>() + GAP * row.len().saturating_sub(1) as f64)
        .collect();
    let height = heights.iter().copied().fold(0.0, f64::max) + 2.0;
    let width = if rows.is_empty() {
        2.0
    } else {
        COLUMN * rows.len() as f64 - 96.0 + 2.0
    };
    // The left edge of each slot's column and the middle of its height. A short layer is
    // centred against the tallest.
    let mut corner = vec![(0.0, 0.0); nodes.len()];
    let mut bends: Vec<Vec<(f64, f64)>> = vec![Vec::new(); links.len()];
    for (l, row) in rows.iter().enumerate() {
        let x = 1.0 + COLUMN * l as f64;
        let mut y = 1.0 + (height - 2.0 - heights[l]) / 2.0;
        for slot in row {
            match *slot {
                Slot::Node(node) => corner[node] = (x, y),
                Slot::Bend(link) => bends[link].push((x, y + BEND / 2.0)),
            }
            y += tall(slot) + GAP;
        }
    }
    let mut out = String::new();
    let _ = write!(
        out,
        "<svg class=\"lm\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"group\" aria-label=\"The statements of the wiki in {} layers, each to the right of what it depends on\">",
        rows.len(),
        w = px(width),
        h = px(height)
    );
    out.push_str("<g class=\"lm-links\">");
    for (i, link) in links.iter().enumerate() {
        // From the right side of what is depended on, through the layers in between, to the
        // left side of what depends on it.
        let (below, above) = (corner[link.to], corner[link.from]);
        let (mut x, mut y) = (below.0 + BOX.0, below.1 + BOX.1 / 2.0);
        let end = (above.0, above.1 + BOX.1 / 2.0);
        let mut d = format!("M{} {}", px(x), px(y));
        let curve = |d: &mut String, from: (f64, f64), to: (f64, f64)| {
            let reach = (to.0 - from.0).abs().max(40.0) * 0.5;
            let _ = write!(
                d,
                "C{} {} {} {} {} {}",
                px(from.0 + reach),
                px(from.1),
                px(to.0 - reach),
                px(to.1),
                px(to.0),
                px(to.1)
            );
        };
        for &(bend_x, bend_y) in &bends[i] {
            curve(&mut d, (x, y), (bend_x, bend_y));
            let _ = write!(d, "H{}", px(bend_x + BOX.0));
            (x, y) = (bend_x + BOX.0, bend_y);
        }
        curve(&mut d, (x, y), end);
        let _ = write!(
            out,
            "<path class=\"k-{}\" d=\"{d}\"/><circle cx=\"{}\" cy=\"{}\" r=\"2.5\"/>",
            esc(&link.kind),
            px(end.0),
            px(end.1)
        );
    }
    out.push_str("</g>");
    for (i, node) in nodes.iter().enumerate() {
        let (x, y) = corner[i];
        let lines = wrap(&node.label, 30, 3);
        let first = y + BOX.1 / 2.0 + 4.0 - 7.5 * (lines.len() as f64 - 1.0);
        let _ = write!(
            out,
            "<a class=\"wikilink lm-node g-{}\" href=\"{}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"3\"/><text>",
            node.family,
            esc(&node.href),
            px(x),
            px(y),
            BOX.0,
            BOX.1
        );
        for (l, line) in lines.iter().enumerate() {
            let _ = write!(
                out,
                "<tspan x=\"{}\" y=\"{}\">{}</tspan>",
                px(x + 12.0),
                px(first + 15.0 * l as f64),
                esc(line)
            );
        }
        out.push_str("</text></a>");
    }
    out.push_str("</svg>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(label: &str) -> Node {
        Node {
            label: label.to_string(),
            href: format!("../{}/", label.to_lowercase().replace(' ', "-")),
            family: "statement",
            data: Vec::new(),
        }
    }

    #[test]
    fn text_is_cut_and_broken_to_fit() {
        assert_eq!(clip("short", 10), "short");
        assert_eq!(clip("a rather long title", 9), "a rather…");
        assert_eq!(wrap("one two three four", 9, 3), ["one two", "three", "four"]);
        // What does not fit in the lines allowed ends the last line, cut.
        assert_eq!(wrap("one two three four five six", 9, 2), ["one two", "three fo…"]);
        assert_eq!(wrap("incomprehensibilities", 8, 2), ["incompr…"]);
        assert!(wrap("", 8, 2).is_empty());
    }

    #[test]
    fn the_explorer_names_every_node_and_link() {
        let nodes = [node("A <b>"), node("B"), node("C")];
        let links = [
            Link {
                from: 0,
                to: 1,
                kind: "uses".to_string(),
            },
            Link {
                from: 2,
                to: 1,
                kind: "link".to_string(),
            },
        ];
        let data = explorer(&nodes, &links, &[(0.0, 0.0), (50.0, 10.0), (-20.0, 80.0)]);
        // Every node with its place, its family, its name and its address, and the ends of
        // every link. Nothing in a name can end the element that holds the data.
        assert_eq!(
            data,
            "{\"box\":[-90,-70,210,220],\"families\":[\"statement\"],\"fields\":[],\"nodes\":[\
             [0,0,0,\"A \\u003cb>\",\"../a-\\u003cb>/\"],[50,10,0,\"B\",\"../b/\"],[-20,80,0,\"C\",\"../c/\"]],\
             \"links\":[0,1,2,1]}"
        );
        // What the page's script filters by is given for every node, in the order of `fields`.
        let tagged = [
            Node {
                data: vec![("topic", "a \"b\"".to_string()), ("review", "draft".to_string())],
                ..node("A")
            },
            Node {
                family: "paper",
                data: vec![("topic", String::new()), ("review", "back\\slash\n".to_string())],
                ..node("B")
            },
        ];
        let data = explorer(&tagged, &[], &[(0.0, 0.0), (1.5, -2.25)]);
        assert!(
            data.contains("\"families\":[\"statement\",\"paper\"],\"fields\":[\"topic\",\"review\"]"),
            "{data}"
        );
        assert!(data.contains("[0,0,0,\"A\",\"../a/\",\"a \\\"b\\\"\",\"draft\"]"), "{data}");
        assert!(
            data.contains("[1.5,-2.2,1,\"B\",\"../b/\",\"\",\"back\\\\slash\\u000a\"]"),
            "{data}"
        );
        assert_eq!(
            explorer(&[], &[], &[]),
            "{\"box\":[-70,-70,140,140],\"families\":[],\"fields\":[],\"nodes\":[],\"links\":[]}"
        );
        // The small picture has the same pages and links, and no names.
        let small = sketch(&nodes[..2], &links[..1], &[(0.0, 0.0), (100.0, 40.0)]);
        assert!(small.starts_with("<svg class=\"gs\" viewBox=\"-24 -24 148 88\""), "{small}");
        assert!(small.contains("d=\"M0 0L100 40\"") && small.matches("<circle").count() == 2 && !small.contains("<text"));
        assert!(sketch(&[], &[], &[]).contains("viewBox=\"-24 -24 48 48\""));
    }

    #[test]
    fn the_neighbourhood_has_both_sides_and_says_what_is_left_out() {
        let left = [Group {
            heading: "Linked from".to_string(),
            nodes: vec![node("One"), node("Two")],
            more: 3,
        }];
        let right = [
            Group {
                heading: "Assumes".to_string(),
                nodes: vec![node("Three")],
                more: 0,
            },
            Group {
                heading: "Links to".to_string(),
                nodes: vec![node("Four")],
                more: 0,
            },
        ];
        let svg = neighbourhood("A page with a long title to break", &left, &right);
        assert_eq!(svg.matches("<a class=\"wikilink gn").count(), 4);
        assert_eq!(svg.matches("<path ").count(), 4);
        assert!(svg.contains(">and 3 more</text>") && svg.contains(">Assumes</text>"));
        assert!(svg.contains(">A page with a long</tspan>"));
        // A page that nothing links to and that links to nothing is still drawn.
        let alone = neighbourhood("Alone", &[], &[]);
        assert!(alone.contains(">Alone</tspan>") && !alone.contains("NaN"));
    }

    #[test]
    fn the_map_puts_each_statement_in_its_layer() {
        let nodes = [node("Definition"), node("Lemma"), node("Theorem")];
        let links = [
            Link {
                from: 1,
                to: 0,
                kind: "uses".to_string(),
            },
            Link {
                from: 2,
                to: 1,
                kind: "proof-uses".to_string(),
            },
        ];
        let rows = crate::layered::layers(3, &[(1, 0), (2, 1)]);
        let svg = map(&nodes, &links, &rows);
        assert!(svg.contains("viewBox=\"0 0 824 60\""), "{svg}");
        // The definition is in the first column and the theorem in the third.
        assert!(svg.contains("href=\"../definition/\"><rect x=\"1\" y=\"1\""));
        assert!(svg.contains("href=\"../theorem/\"><rect x=\"613\" y=\"1\""));
        assert_eq!(svg.matches("<path class=\"k-").count(), 2);
        assert!(map(&[], &[], &[]).contains("in 0 layers"));

        // A link that passes a layer runs level through it, between the nodes there.
        let links = [
            Link {
                from: 1,
                to: 0,
                kind: "uses".to_string(),
            },
            Link {
                from: 2,
                to: 1,
                kind: "uses".to_string(),
            },
            Link {
                from: 2,
                to: 0,
                kind: "assumes".to_string(),
            },
        ];
        let rows = crate::layered::layers(3, &[(1, 0), (2, 1), (2, 0)]);
        let svg = map(&nodes, &links, &rows);
        let long = svg
            .split("<path class=\"k-assumes\" d=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        assert!(long.contains('H') && long.matches('C').count() == 2, "{long}");
    }
}
