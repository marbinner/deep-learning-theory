//! The drawings of the graph as SVG without any script: the neighbourhood of one page, and the
//! small picture of the whole graph. Colours and type come from the site's stylesheet through
//! class names. Every node of a neighbourhood is a link to its page.

use std::fmt::Write as _;

use crate::data::Graph;

pub struct Node {
    pub label: String,
    /// The address of the page, from the page that shows the drawing.
    pub href: String,
    /// The family of the note, which decides the colour: `article`, `statement`, `paper` or `hub`.
    pub family: &'static str,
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

// ---- The whole graph as a small picture ---------------------------------------------------

/// The radius of a node with the given number of links.
fn radius(links: usize, preview: bool) -> f64 {
    let root = (links as f64).sqrt();
    if preview { (0.8 + 0.075 * root).min(4.0) } else { 5.0 + 1.6 * root }
}

/// How many pages the small picture shows at most: those with the most links. Beyond that it
/// would be a file too large for what it shows.
pub const SKETCHED: usize = 6000;

/// How many pages the picture on the front page shows at most. It is part of that page and a
/// few hundred points wide on a screen, where more dots are not more to see.
pub const SKETCHED_SMALL: usize = 320;

/// The front page shows only the most connected pages at the scale of a thumbnail.
pub fn thumbnail(graph: &Graph) -> String {
    draw_sketch(graph, SKETCHED_SMALL, true)
}

/// The whole graph as a small picture without names: a dot for each page and a line for each
/// link, coloured by the family of the page's type. It stands for the graph where a page links
/// to it, and where the graph cannot be explored. It shows the `most` pages with the most
/// links, and the links between them.
pub fn sketch(graph: &Graph, most: usize) -> String {
    draw_sketch(graph, most, false)
}

fn draw_sketch(graph: &Graph, most: usize, preview: bool) -> String {
    let n = graph.nodes();
    let mut degree = vec![0usize; n];
    for &(a, b) in &graph.ends {
        degree[a as usize] += 1;
        degree[b as usize] += 1;
    }
    let mut kept = vec![true; n];
    if n > most {
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&i| (std::cmp::Reverse(degree[i]), i));
        kept = vec![false; n];
        for &i in &order[..most] {
            kept[i] = true;
        }
    }
    let position = |i: u32| {
        let (x, y) = graph.at[i as usize];
        (f64::from(x), f64::from(y))
    };
    let (mut left, mut top, mut right, mut bottom) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for i in (0..n).filter(|&i| kept[i]) {
        let (x, y) = position(i as u32);
        (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
    }
    if n == 0 || most == 0 {
        (left, top, right, bottom) = (0.0, 0.0, 0.0, 0.0);
    }
    // A large layout spans tens of thousands of units. On the front page that
    // leaves even a well-connected page smaller than one pixel. Give the preview
    // its own coordinates, roughly one unit per pixel, and size the dots there.
    // The same transform places a dot and the ends of its links.
    let span = (right - left).max(bottom - top);
    let scale = if preview && span > 0.0 { 260.0 / span } else { 1.0 };
    let pad = if preview { 6.0 } else { 24.0 };
    let project = |x, y| if preview { ((x - left) * scale, (y - top) * scale) } else { (x, y) };
    let (left, top) = project(left, top);
    let (right, bottom) = project(right, bottom);
    let at = |i| {
        let (x, y) = position(i);
        project(x, y)
    };
    let mut out = String::new();
    let _ = write!(
        out,
        "<svg class=\"gs\" viewBox=\"{} {} {} {}\" aria-hidden=\"true\"><path class=\"gs-links\" d=\"",
        px(left - pad),
        px(top - pad),
        px(right - left + 2.0 * pad),
        px(bottom - top + 2.0 * pad)
    );
    for &(a, b) in graph.ends.iter().filter(|&&(a, b)| kept[a as usize] && kept[b as usize]) {
        let (p, q) = (at(a), at(b));
        let _ = write!(out, "M{} {}L{} {}", px(p.0), px(p.1), px(q.0), px(q.1));
    }
    out.push_str("\"/>");
    for i in (0..n).filter(|&i| kept[i]) {
        let (x, y) = at(i as u32);
        let colour = graph
            .tables
            .kinds
            .get(graph.kind[i] as usize)
            .map_or("hub", |kind| kind.colour.as_str());
        let _ = write!(
            out,
            "<circle class=\"g-{}\" cx=\"{}\" cy=\"{}\" r=\"{}\"/>",
            esc(colour),
            px(x),
            px(y),
            px(radius(degree[i], preview))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn node(label: &str) -> Node {
        Node {
            label: label.to_string(),
            href: format!("../{}/", label.to_lowercase().replace(' ', "-")),
            family: "statement",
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
    fn the_small_picture_has_every_page_and_link_and_no_names() {
        let mut graph = crate::synthetic::wiki_like(3, 2, &crate::synthetic::tables());
        graph.at = vec![(0.0, 0.0), (100.0, 40.0), (50.0, 0.0)];
        graph.ends = vec![(0, 1), (1, 2)];
        let small = sketch(&graph, SKETCHED);
        assert!(small.starts_with("<svg class=\"gs\" viewBox=\"-24 -24 148 88\""), "{small}");
        assert!(small.contains("d=\"M0 0L100 40M100 40L50 0\"") && small.matches("<circle").count() == 3 && !small.contains("<text"));
        assert!(sketch(&Graph::default(), SKETCHED).contains("viewBox=\"-24 -24 48 48\""));
        // A large graph shows its pages with the most links.
        let large = crate::synthetic::wiki_like(SKETCHED + 500, 3 * SKETCHED, &crate::synthetic::tables());
        assert_eq!(sketch(&large, SKETCHED).matches("<circle").count(), SKETCHED);
        assert_eq!(thumbnail(&large).matches("<circle").count(), SKETCHED_SMALL);
    }

    #[test]
    fn the_preview_fits_the_page_even_as_the_graph_spreads_out() {
        let mut graph = crate::synthetic::wiki_like(3, 2, &crate::synthetic::tables());
        graph.ends = vec![(0, 1), (1, 2)];
        graph.at = vec![(-50.0, 10.0), (50.0, 60.0), (0.0, 10.0)];
        let preview = thumbnail(&graph);
        assert!(preview.contains("viewBox=\"-6 -6 272 142\""));
        assert!(preview.contains("d=\"M0 0L260 130M260 130L130 0\""));
        assert!(preview.contains("cx=\"260\" cy=\"130\" r=\"0.9\""));
        graph.at = vec![(0.0, 0.0), (20000.0, 10000.0), (10000.0, 0.0)];
        assert_eq!(thumbnail(&graph), preview);
        graph.at.fill((0.0, 0.0));
        assert!(thumbnail(&graph).contains("viewBox=\"-6 -6 12 12\""));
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
}
