//! Measures the graph of all pages at a size: how long the build takes to find its communities
//! and lay it out, how good the layout is, how large its file is, and how long each kind of
//! frame of the explorer takes. Run it optimised:
//!
//! ```sh
//! cargo run --release -p dlt-graph --example measure -- 50000 200000
//! ```
//!
//! With `--direct`, the layout is also made in one go, without levels, for comparison.

use std::time::Instant;

use dlt_graph::community;
use dlt_graph::data::Graph;
use dlt_graph::explore::{Explorer, Lens};
use dlt_graph::layout;
use dlt_graph::synthetic;

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// How long a link is, as a share of the distance between two pages drawn at random: the
/// smaller, the more the layout keeps linked pages together.
fn stretch(at: &[(f64, f64)], links: &[(usize, usize)]) -> f64 {
    let n = at.len();
    let link = links.iter().map(|&(a, b)| distance(at[a], at[b])).sum::<f64>() / links.len().max(1) as f64;
    let random = (0..n).map(|k| distance(at[k], at[(k * 7919 + 13) % n])).sum::<f64>() / n.max(1) as f64;
    link / random
}

/// The milliseconds that `f` takes, as the middle of `rounds` runs.
fn time(rounds: usize, mut f: impl FnMut(usize)) -> f64 {
    let mut times: Vec<f64> = (0..rounds)
        .map(|round| {
            let start = Instant::now();
            f(round);
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[rounds / 2]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |k: usize, otherwise: usize| args.get(k).and_then(|a| a.parse().ok()).unwrap_or(otherwise);
    let (nodes, links) = (number(0, 50_000), number(1, 200_000));
    let direct = args.iter().any(|a| a == "--direct");

    let mut graph = synthetic::wiki_like(nodes, links, &synthetic::tables());
    let ends: Vec<(usize, usize)> = graph.ends.iter().map(|&(a, b)| (a as usize, b as usize)).collect();
    println!("graph: {nodes} pages, {} links", ends.len());

    let start = Instant::now();
    let levels = community::levels(nodes, &ends);
    let found = community::communities(nodes, &levels);
    let communities = found.iter().max().map_or(0, |&c| c + 1);
    println!(
        "communities: {:.0} ms, {} levels, {communities} communities, modularity {:.3}",
        start.elapsed().as_secs_f64() * 1000.0,
        levels.len(),
        community::modularity(nodes, &ends, &found)
    );
    let start = Instant::now();
    let at = layout::lay_out(nodes, &ends, &levels);
    println!(
        "layout by levels: {:.0} ms, stretch {:.3}",
        start.elapsed().as_secs_f64() * 1000.0,
        stretch(&at, &ends)
    );
    if direct {
        let start = Instant::now();
        let mut simulation = dlt_graph::force::Simulation::new(nodes, &ends);
        simulation.settle();
        println!(
            "layout in one go: {:.0} ms, stretch {:.3}",
            start.elapsed().as_secs_f64() * 1000.0,
            stretch(&simulation.at, &ends)
        );
    }

    let may: Vec<bool> = graph.kind.iter().map(|&k| k <= 1).collect();
    graph.heads = community::heads(&found, &ends, &may).into_iter().map(|h| h as u32).collect();
    graph.community = found.iter().map(|&c| c as u32).collect();
    graph.at = at.iter().map(|&(x, y)| (x as f32, y as f32)).collect();
    let bytes = graph.to_bytes();
    let names = graph.names();
    println!("files: {} bytes of numbers, {} bytes of names", bytes.len(), names.len());

    // What the page does when the data has arrived.
    let start = Instant::now();
    let read = Graph::read(&bytes, &names).expect("the files read back");
    let mut e = Explorer::new(read);
    e.resize(1600.0, 1000.0, 1.0);
    e.frame(0.0);
    println!(
        "first frame after the data arrived: {:.1} ms",
        start.elapsed().as_secs_f64() * 1000.0
    );

    // Panning and zooming over the whole graph, and close in.

    let pan = time(41, |round| {
        e.pan(if round % 2 == 0 { 7.0 } else { -7.0 }, 3.0);
        e.frame(round as f64 * 16.0);
    });
    let zoom = time(41, |round| {
        e.zoom_by(if round % 2 == 0 { 1.1 } else { 1.0 / 1.1 }, 800.0, 500.0);
        e.frame(round as f64 * 16.0);
    });
    println!(
        "whole graph: pan {pan:.3} ms, zoom {zoom:.3} ms per frame, {} names",
        e.names().count()
    );
    for factor in [3.0, 10.0, 30.0] {
        e.fit();
        e.zoom_by(factor, 800.0, 500.0);
        let pan = time(41, |round| {
            e.pan(if round % 2 == 0 { 7.0 } else { -7.0 }, 3.0);
            e.frame(round as f64 * 16.0);
        });
        println!(
            "zoomed in {factor}x (detail {:.2}): pan {pan:.3} ms per frame, {} names",
            e.detail(),
            e.names().count()
        );
    }
    // A fast sweep close in: the view leaves what was chosen to draw, which is chosen again.
    e.fit();
    e.zoom_by(10.0, 800.0, 500.0);
    let mut slowest = 0.0f64;
    let sweep = time(41, |round| {
        let start = Instant::now();
        e.pan(-600.0, if round % 2 == 0 { 40.0 } else { -40.0 });
        e.frame(round as f64 * 16.0);
        slowest = slowest.max(start.elapsed().as_secs_f64() * 1000.0);
    });
    println!("sweeping close in, 600 pixels a frame: {sweep:.3} ms per frame, the slowest {slowest:.3} ms");

    // What stands out changes: a page is selected, the focus widened, a lens chosen.
    e.fit();
    let restyle = time(21, |round| {
        e.select(Some(round * 37 % nodes), false);
        e.frame(0.0);
    });
    e.set_depth(2);
    let focus = time(21, |round| {
        e.select(Some(round * 53 % nodes), false);
        e.frame(0.0);
    });
    e.select(None, false);
    e.set_lens(Lens::RestsOn);
    let lens = time(21, |round| {
        e.set_lens(if round % 2 == 0 { Lens::Catalogue } else { Lens::Open });
        e.frame(0.0);
    });
    println!("select a page: {restyle:.2} ms; with two steps of focus: {focus:.2} ms; change of lens: {lens:.2} ms");

    // Hovering: the pointer moves over the picture.
    e.set_lens(Lens::Everything);
    e.select(None, false);
    e.zoom_by(8.0, 800.0, 500.0);
    e.frame(0.0);
    let hover = time(41, |round| {
        e.pointer_move(1, 400.0 + (round * 13 % 800) as f64, 300.0 + (round * 7 % 400) as f64, false);
        e.frame(0.0);
    });
    println!("pointer moving over the pages: {hover:.3} ms per frame");

    // Dragging a page with many links.
    let i = (0..nodes)
        .max_by_key(|&i| ends.iter().filter(|&&(a, b)| a == i || b == i).count())
        .unwrap_or(0);
    let p = e.place(i);
    e.fit();
    e.zoom_by(8.0, 800.0, 500.0);
    let c = e.camera();
    let (sx, sy) = ((p.0 - c.x) * c.zoom + 800.0, (p.1 - c.y) * c.zoom + 500.0);
    e.pan(800.0 - sx, 500.0 - sy);
    e.frame(0.0);
    e.pointer_down(1, 800.0, 500.0, false, false);
    let drag = time(41, |round| {
        e.pointer_move(1, 800.0 + 5.0 * round as f64, 500.0, false);
        e.frame(round as f64 * 16.0);
    });
    e.pointer_up(1, false);
    let mut settle = 0;
    while e.dragging() && settle < 2000 {
        e.frame(1000.0 + settle as f64 * 16.0);
        settle += 1;
    }
    println!("dragging the page with most links: {drag:.3} ms per frame; at rest after {settle} frames");
}
