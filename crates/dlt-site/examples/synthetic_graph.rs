//! Writes the two files of a made-up graph as large as the wiki may one day grow, with the
//! types and relations of the site, so that the page of the graph can be tried and measured on
//! it: they take the place of `graph/graph.bin` and `graph/names.txt` in a built site.
//!
//! cargo run --release -p dlt-site --example synthetic_graph -- <pages> <links> <folder>

use std::time::Instant;

use dlt_graph::{layout, synthetic};
use dlt_site::graphs;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [nodes, links, folder] = arguments.as_slice() else {
        eprintln!("usage: synthetic_graph <pages> <links> <folder>");
        std::process::exit(2);
    };
    let (nodes, links): (usize, usize) = (nodes.parse().expect("a number of pages"), links.parse().expect("a number of links"));
    let tables = graphs::tables();
    let mut graph = synthetic::wiki_like(nodes, links, &tables);
    let may: Vec<bool> = graph
        .kind
        .iter()
        .map(|&k| matches!(tables.kinds[k as usize].colour.as_str(), "article" | "hub"))
        .collect();
    let started = Instant::now();
    layout::finish(&mut graph, &may);
    let laid_out = started.elapsed();
    let folder = std::path::Path::new(folder);
    std::fs::create_dir_all(folder).expect("a folder to write to");
    let numbers = graph.to_bytes();
    let names = graph.names();
    std::fs::write(folder.join("graph.bin"), &numbers).expect("graph.bin is written");
    std::fs::write(folder.join("names.txt"), &names).expect("names.txt is written");
    println!(
        "{} pages, {} links, {} communities, laid out in {:.1} s; graph.bin {} bytes, names.txt {} bytes",
        graph.nodes(),
        graph.links(),
        graph.communities(),
        laid_out.as_secs_f64(),
        numbers.len(),
        names.len()
    );
}
