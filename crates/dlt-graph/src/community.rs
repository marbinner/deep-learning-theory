//! Communities: groups of pages that link more among themselves than with the rest, found by
//! the method of Blondel, Guillaume, Lambiotte and Lefebvre ("Louvain"). Each node in turn
//! moves to the community of a neighbour if that raises the modularity of the partition; when
//! no move does, each community becomes one node of a smaller graph, and the same is done
//! again. What it finds at each round is a level, and the levels are the coarse graphs that a
//! large graph is laid out from (see [`crate::layout`]).
//!
//! Nodes are visited in their order, their neighbours in theirs, and a tie goes to the
//! community met first, so the same graph always has the same communities.

/// A graph with weights on its links, as each level of the method sees it: for each node, its
/// neighbours with the weight of the link, and a link from a node to itself for the links
/// inside the community that it stands for.
struct Weighted {
    start: Vec<usize>,
    next: Vec<(usize, f64)>,
    /// The sum of the weights of each node's links, a link to itself counted from both ends.
    degree: Vec<f64>,
    /// The sum of all degrees: twice the weight of all links.
    total: f64,
}

impl Weighted {
    /// The graph of links between distinct nodes, each with weight one, counted once however
    /// often it is given.
    fn of(nodes: usize, links: &[(usize, usize)]) -> Weighted {
        let mut pairs: Vec<(usize, usize, f64)> = links
            .iter()
            .filter(|&&(a, b)| a != b && a < nodes && b < nodes)
            .flat_map(|&(a, b)| [(a, b, 1.0), (b, a, 1.0)])
            .collect();
        pairs.sort_by_key(|&(a, b, _)| (a, b));
        pairs.dedup_by_key(|&mut (a, b, _)| (a, b));
        Weighted::from_pairs(nodes, &pairs)
    }

    /// The graph of the given weighted links, sorted, each given from both ends.
    fn from_pairs(nodes: usize, pairs: &[(usize, usize, f64)]) -> Weighted {
        let mut start = vec![0; nodes + 1];
        for &(a, _, _) in pairs {
            start[a + 1] += 1;
        }
        for i in 0..nodes {
            start[i + 1] += start[i];
        }
        let next: Vec<(usize, f64)> = pairs.iter().map(|&(_, b, w)| (b, w)).collect();
        let degree: Vec<f64> = (0..nodes)
            .map(|i| next[start[i]..start[i + 1]].iter().map(|&(_, w)| w).sum())
            .collect();
        let total = degree.iter().sum();
        Weighted {
            start,
            next,
            degree,
            total,
        }
    }

    fn len(&self) -> usize {
        self.degree.len()
    }

    fn around(&self, i: usize) -> &[(usize, f64)] {
        &self.next[self.start[i]..self.start[i + 1]]
    }

    /// One round: moves nodes between communities while that raises the modularity, and
    /// returns the community of each node, numbered from zero in the order of their first
    /// nodes. `None` when no node moved.
    fn round(&self) -> Option<Vec<usize>> {
        let n = self.len();
        if self.total == 0.0 {
            return None;
        }
        let mut community: Vec<usize> = (0..n).collect();
        // The sum of the degrees in each community.
        let mut sum: Vec<f64> = self.degree.clone();
        // For the node being moved: the weight of its links into each neighbouring community.
        let mut into = vec![0.0; n];
        let mut near: Vec<usize> = Vec::new();
        // Which visit of a node last put each community on its list, counted from one.
        let mut listed = vec![0usize; n];
        let mut visit = 0;
        let mut moved_any = false;
        for _ in 0..40 {
            let mut moved = 0;
            for i in 0..n {
                let own = community[i];
                let k = self.degree[i];
                visit += 1;
                near.clear();
                near.push(own);
                listed[own] = visit;
                into[own] = 0.0;
                for &(j, w) in self.around(i) {
                    if j == i {
                        continue;
                    }
                    let c = community[j];
                    if listed[c] != visit {
                        listed[c] = visit;
                        near.push(c);
                    }
                    into[c] += w;
                }
                sum[own] -= k;
                // What joining a community adds to the modularity, times half the total.
                let gain = |c: usize| into[c] - sum[c] * k / self.total;
                // A node moves only for a clear gain; of communities that gain as much, the
                // one met first among its neighbours wins.
                let mut best = own;
                let mut best_gain = gain(own);
                for &c in &near[1..] {
                    let g = gain(c);
                    if g > best_gain + 1e-12 {
                        best = c;
                        best_gain = g;
                    }
                }
                sum[best] += k;
                community[i] = best;
                if best != own {
                    moved += 1;
                }
                for &c in &near {
                    into[c] = 0.0;
                }
            }
            if moved == 0 {
                break;
            }
            moved_any = true;
        }
        if !moved_any {
            return None;
        }
        // Numbered in the order of their first nodes.
        let mut number = vec![usize::MAX; n];
        let mut count = 0;
        for c in community.iter_mut() {
            if number[*c] == usize::MAX {
                number[*c] = count;
                count += 1;
            }
            *c = number[*c];
        }
        (count < n).then_some(community)
    }

    /// The graph whose nodes are the given communities, with the links between them summed.
    fn fold(&self, community: &[usize]) -> Weighted {
        let count = community.iter().max().map_or(0, |&c| c + 1);
        let mut pairs: Vec<(usize, usize, f64)> = Vec::with_capacity(self.next.len());
        for i in 0..self.len() {
            for &(j, w) in self.around(i) {
                pairs.push((community[i], community[j], w));
            }
        }
        pairs.sort_by_key(|&(a, b, _)| (a, b));
        let mut merged: Vec<(usize, usize, f64)> = Vec::with_capacity(pairs.len());
        for (a, b, w) in pairs {
            match merged.last_mut() {
                Some(last) if last.0 == a && last.1 == b => last.2 += w,
                _ => merged.push((a, b, w)),
            }
        }
        Weighted::from_pairs(count, &merged)
    }
}

/// The levels of communities of a graph. The first level gives the community of each node, and
/// each further level the community of each community of the level before. Empty when no two
/// nodes belong together.
pub fn levels(nodes: usize, links: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut graph = Weighted::of(nodes, links);
    let mut levels = Vec::new();
    while let Some(community) = graph.round() {
        graph = graph.fold(&community);
        levels.push(community);
        if levels.len() >= 12 {
            break;
        }
    }
    levels
}

/// The community of each node at the last level, numbered by size: the largest community is
/// the first, and of two that are as large the one with the first node comes first.
pub fn communities(nodes: usize, levels: &[Vec<usize>]) -> Vec<usize> {
    let mut community: Vec<usize> = (0..nodes).collect();
    for level in levels {
        for c in community.iter_mut() {
            *c = level[*c];
        }
    }
    let count = community.iter().max().map_or(0, |&c| c + 1);
    let mut size = vec![0usize; count];
    let mut first = vec![usize::MAX; count];
    for (i, &c) in community.iter().enumerate() {
        size[c] += 1;
        first[c] = first[c].min(i);
    }
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&c| (std::cmp::Reverse(size[c]), first[c]));
    let mut number = vec![0; count];
    for (k, &c) in order.iter().enumerate() {
        number[c] = k;
    }
    community.iter().map(|&c| number[c]).collect()
}

/// The node that names each community: of its nodes that may name it (`may`), the one with the
/// most links inside the community, and if none may, the one with the most links inside it of
/// all. Of two with as many links, the first.
pub fn heads(community: &[usize], links: &[(usize, usize)], may: &[bool]) -> Vec<usize> {
    let count = community.iter().max().map_or(0, |&c| c + 1);
    let mut inside = vec![0usize; community.len()];
    for &(a, b) in links {
        if a != b && a < community.len() && b < community.len() && community[a] == community[b] {
            inside[a] += 1;
            inside[b] += 1;
        }
    }
    let mut head: Vec<Option<usize>> = vec![None; count];
    for (i, &c) in community.iter().enumerate() {
        let better = match head[c] {
            None => true,
            Some(h) => (may.get(i) == Some(&true), inside[i]) > (may.get(h) == Some(&true), inside[h]),
        };
        if better {
            head[c] = Some(i);
        }
    }
    head.into_iter().map(|h| h.unwrap_or(0)).collect()
}

/// The modularity of a partition: the share of links inside communities less the share that
/// would be expected if links were drawn at random with the same degrees.
pub fn modularity(nodes: usize, links: &[(usize, usize)], community: &[usize]) -> f64 {
    let graph = Weighted::of(nodes, links);
    if graph.total == 0.0 {
        return 0.0;
    }
    let count = community.iter().max().map_or(0, |&c| c + 1);
    let mut inside = vec![0.0; count];
    let mut sum = vec![0.0; count];
    for i in 0..nodes {
        sum[community[i]] += graph.degree[i];
        for &(j, w) in graph.around(i) {
            if community[j] == community[i] {
                inside[community[i]] += w;
            }
        }
    }
    (0..count).map(|c| inside[c] / graph.total - (sum[c] / graph.total).powi(2)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Groups of nodes, each a ring with chords, and a few links between neighbouring groups.
    fn groups(count: usize, size: usize) -> Vec<(usize, usize)> {
        let mut links = Vec::new();
        for g in 0..count {
            let base = g * size;
            for i in 0..size {
                links.push((base + i, base + (i + 1) % size));
                links.push((base + i, base + (i + 3) % size));
            }
            links.push((base, ((g + 1) % count) * size + 1));
        }
        links
    }

    #[test]
    fn groups_that_link_among_themselves_are_found() {
        let links = groups(6, 12);
        let levels = levels(72, &links);
        let community = communities(72, &levels);
        // Every group is one community, and no two groups share one.
        for g in 0..6 {
            let c = community[g * 12];
            assert!((0..12).all(|i| community[g * 12 + i] == c), "{community:?}");
        }
        let mut distinct: Vec<usize> = (0..6).map(|g| community[g * 12]).collect();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), 6);
        assert!(modularity(72, &links, &community) > 0.7);
        // Each community is named by the node with most links inside it of those that may.
        let may: Vec<bool> = (0..72).map(|i| i % 12 == 5).collect();
        let heads = heads(&community, &links, &may);
        assert_eq!(heads.len(), 6);
        assert!(heads.iter().all(|&h| h % 12 == 5));
    }

    #[test]
    fn the_communities_are_the_same_every_time_and_the_largest_comes_first() {
        // Groups of different sizes, given in a jumbled order.
        let mut links = groups(3, 20);
        links.extend(groups(4, 8).into_iter().map(|(a, b)| (a + 60, b + 60)));
        links.push((0, 60));
        links.reverse();
        let first = communities(92, &levels(92, &links));
        assert_eq!(first, communities(92, &levels(92, &links)));
        let size = |c: usize| first.iter().filter(|&&k| k == c).count();
        let count = first.iter().max().unwrap() + 1;
        assert!((1..count).all(|c| size(c - 1) >= size(c)), "{first:?}");
        assert_eq!(first[0], 0);
    }

    #[test]
    fn a_graph_without_links_has_no_levels() {
        assert!(levels(5, &[]).is_empty());
        assert_eq!(communities(3, &[]), vec![0, 1, 2]);
        assert!(levels(0, &[]).is_empty());
        // A link from a node to itself, or to a node that does not exist, is left out.
        assert!(levels(2, &[(0, 0), (1, 7)]).is_empty());
        assert_eq!(heads(&[], &[], &[]), Vec::<usize>::new());
    }
}
