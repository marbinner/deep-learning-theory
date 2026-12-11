//! Laying out a large graph level by level. The levels of communities (see
//! [`crate::community`]) are coarser and coarser graphs of the same graph: the coarsest is laid
//! out first, each community as one node that weighs as much as its pages; then the nodes of
//! each finer level start around the place of their community and settle in fewer and gentler
//! steps, down to the pages themselves. A community thus ends up as one region of the plane,
//! which is what the reader sees when the whole graph is shown, and the pages take a fraction
//! of the steps that laying them all out from the start would take.

use crate::community;
use crate::data::Graph;
use crate::force::{LENGTH, Simulation};

/// Below this many nodes, the graph is laid out in one go.
const SMALL: usize = 300;

/// The graph of one level: what each node weighs, and the links between distinct nodes.
struct Level {
    weight: Vec<f64>,
    links: Vec<(usize, usize)>,
}

impl Level {
    /// The next coarser level: one node for each community.
    fn fold(&self, community: &[usize]) -> Level {
        let count = community.iter().max().map_or(0, |&c| c + 1);
        let mut weight = vec![0.0; count];
        for (i, &c) in community.iter().enumerate() {
            weight[c] += self.weight[i];
        }
        let mut links: Vec<(usize, usize)> = self
            .links
            .iter()
            .map(|&(a, b)| (community[a].min(community[b]), community[a].max(community[b])))
            .filter(|&(a, b)| a != b)
            .collect();
        links.sort_unstable();
        links.dedup();
        Level { weight, links }
    }

    /// The links with the length that each wants: that of two regions which hold as many
    /// pages as the two nodes stand for, side by side.
    fn springs(&self) -> Vec<(usize, usize, f64)> {
        self.links
            .iter()
            .map(|&(a, b)| (a, b, LENGTH * (self.weight[a].sqrt() + self.weight[b].sqrt()) / 2.0))
            .collect()
    }
}

/// Where each of `nodes` nodes goes. `levels` are the levels of communities of the graph.
pub fn lay_out(nodes: usize, links: &[(usize, usize)], levels: &[Vec<usize>]) -> Vec<(f64, f64)> {
    if nodes < SMALL || levels.is_empty() {
        let mut simulation = Simulation::new(nodes, links);
        simulation.settle();
        return simulation.at;
    }
    let mut graphs = vec![Level {
        weight: vec![1.0; nodes],
        links: links.iter().copied().filter(|&(a, b)| a != b && a < nodes && b < nodes).collect(),
    }];
    for community in levels {
        let coarser = graphs[graphs.len() - 1].fold(community);
        graphs.push(coarser);
    }
    // The coarsest level from the start, in full.
    let top = &graphs[graphs.len() - 1];
    let mut simulation = Simulation::weighted(&top.weight, &top.springs());
    simulation.settle();
    let mut at = simulation.at;
    // Each finer level from the places of its communities.
    for depth in (0..levels.len()).rev() {
        let (level, coarse, community) = (&graphs[depth], &graphs[depth + 1], &levels[depth]);
        // The nodes of a community lie on a spiral round its place, as far out as a region
        // that holds its pages reaches.
        let mut members = vec![0usize; coarse.weight.len()];
        for &c in community {
            members[c] += 1;
        }
        let mut seen = vec![0usize; coarse.weight.len()];
        let start: Vec<(f64, f64)> = community
            .iter()
            .map(|&c| {
                let k = seen[c];
                seen[c] += 1;
                let reach = LENGTH * coarse.weight[c].sqrt() * 0.45;
                let radius = reach * ((k as f64 + 0.5) / members[c] as f64).sqrt();
                let angle = k as f64 * std::f64::consts::PI * (3.0 - 5f64.sqrt()) + c as f64;
                (at[c].0 + radius * angle.cos(), at[c].1 + radius * angle.sin())
            })
            .collect();
        let mut simulation = Simulation::weighted(&level.weight, &level.springs());
        simulation.place(&start);
        // The pages themselves get the most steps; the levels between them and the top fewer.
        if depth == 0 {
            simulation.warm(0.25, 120);
        } else {
            simulation.warm(0.35, 90);
        }
        simulation.settle();
        at = simulation.at;
    }
    at
}

/// Lays out a graph that has every part but its places and communities: finds its communities,
/// names each by the node with the most links inside it of those that `may_name`, and places
/// its nodes.
pub fn finish(graph: &mut Graph, may_name: &[bool]) {
    let n = graph.nodes();
    let links: Vec<(usize, usize)> = graph.ends.iter().map(|&(a, b)| (a as usize, b as usize)).collect();
    let levels = community::levels(n, &links);
    let community = community::communities(n, &levels);
    graph.heads = community::heads(&community, &links, may_name)
        .into_iter()
        .map(|h| h as u32)
        .collect();
    graph.community = community.into_iter().map(|c| c as u32).collect();
    graph.at = lay_out(n, &links, &levels).into_iter().map(|(x, y)| (x as f32, y as f32)).collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synthetic;

    fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
        ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
    }

    #[test]
    fn a_large_graph_is_laid_out_by_levels_with_its_communities_together() {
        let graph = synthetic::wiki_like(3000, 11000, &synthetic::tables());
        let links: Vec<(usize, usize)> = graph.ends.iter().map(|&(a, b)| (a as usize, b as usize)).collect();
        let levels = community::levels(3000, &links);
        assert!(levels.len() >= 2, "{} levels", levels.len());
        let at = lay_out(3000, &links, &levels);
        assert_eq!(at, lay_out(3000, &links, &levels));
        assert!(at.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
        // Linked pages lie closer together than pages drawn at random, and pages of one
        // community closer than pages of different ones.
        let mean_link = links.iter().map(|&(a, b)| distance(at[a], at[b])).sum::<f64>() / links.len() as f64;
        let mut pairs = 0.0;
        let mut spread = 0.0;
        for k in 0..3000 {
            spread += distance(at[k], at[(k * 7919 + 13) % 3000]);
            pairs += 1.0;
        }
        assert!(
            mean_link < 0.4 * spread / pairs,
            "links {mean_link}, random pairs {}",
            spread / pairs
        );
        let community = community::communities(3000, &levels);
        let (mut same, mut same_count, mut other, mut other_count) = (0.0, 0.0, 0.0, 0.0);
        for k in 0..3000 {
            let j = (k * 7919 + 13) % 3000;
            if community[k] == community[j] {
                same += distance(at[k], at[j]);
                same_count += 1.0;
            } else {
                other += distance(at[k], at[j]);
                other_count += 1.0;
            }
        }
        assert!(same / same_count < 0.6 * other / other_count);
        // No two pages share a place.
        let mut sorted = at.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!(sorted.windows(2).all(|pair| distance(pair[0], pair[1]) > 0.5));
    }

    #[test]
    fn a_graph_is_finished_with_places_and_communities() {
        let mut graph = synthetic::wiki_like(600, 1800, &synthetic::tables());
        let may: Vec<bool> = graph.kind.iter().map(|&k| k == 0).collect();
        finish(&mut graph, &may);
        assert_eq!(graph.at.len(), 600);
        let c = graph.communities();
        assert!(c > 1 && graph.community.iter().all(|&k| (k as usize) < c));
        // Each community is named by one of its own nodes.
        assert!(
            graph
                .heads
                .iter()
                .enumerate()
                .all(|(k, &h)| graph.community[h as usize] as usize == k)
        );
        let mut small = Graph::default();
        finish(&mut small, &[]);
        assert!(small.at.is_empty() && small.heads.is_empty());
    }
}
