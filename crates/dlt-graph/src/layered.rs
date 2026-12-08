//! Layers for a graph of dependencies: every node goes one layer beyond the last of the nodes
//! that it depends on, and within a layer the nodes are ordered so that links cross little.
//! A link that passes over a layer gets a place in that layer too, so that it can be drawn
//! between the nodes there and not across them.

/// What holds a place in a layer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Node(usize),
    /// Where the dependency with this position in the list passes through the layer.
    Bend(usize),
}

/// The layers in order, each with its slots in order. `depends` lists pairs `(a, b)` for
/// "`a` depends on `b`". A dependency that would close a cycle is ignored, as is one on a node
/// that does not exist.
pub fn layers(nodes: usize, depends: &[(usize, usize)]) -> Vec<Vec<Slot>> {
    let mut on: Vec<Vec<usize>> = vec![Vec::new(); nodes];
    for &(a, b) in depends {
        if a < nodes && b < nodes && a != b && !on[a].contains(&b) {
            on[a].push(b);
        }
    }
    // The layer of a node is the length of the longest chain of dependencies below it.
    let mut layer: Vec<Option<usize>> = vec![None; nodes];
    let mut open = vec![false; nodes];
    fn depth(node: usize, on: &[Vec<usize>], layer: &mut [Option<usize>], open: &mut [bool]) -> usize {
        if let Some(known) = layer[node] {
            return known;
        }
        open[node] = true;
        let mut deepest = 0;
        for &below in &on[node] {
            // A node that is still open is above this one on the way down: a cycle.
            if !open[below] {
                deepest = deepest.max(depth(below, on, layer, open) + 1);
            }
        }
        open[node] = false;
        layer[node] = Some(deepest);
        deepest
    }
    for node in 0..nodes {
        depth(node, &on, &mut layer, &mut open);
    }
    let mut layer: Vec<usize> = layer.into_iter().map(|l| l.unwrap_or(0)).collect();

    // The slots: the nodes, then a bend in every layer that a dependency passes. `beside`
    // joins each slot to those it is linked to in the layers before and after.
    let mut slots: Vec<Slot> = (0..nodes).map(Slot::Node).collect();
    let mut beside: Vec<Vec<usize>> = vec![Vec::new(); nodes];
    let mut seen: Vec<(usize, usize)> = Vec::new();
    for (index, &(a, b)) in depends.iter().enumerate() {
        if a >= nodes || b >= nodes || layer[a] <= layer[b] || seen.contains(&(a, b)) {
            continue;
        }
        seen.push((a, b));
        let mut last = b;
        for between in layer[b] + 1..layer[a] {
            let bend = slots.len();
            slots.push(Slot::Bend(index));
            layer.push(between);
            beside.push(vec![last]);
            beside[last].push(bend);
            last = bend;
        }
        beside[a].push(last);
        beside[last].push(a);
    }

    let count = layer.iter().max().map_or(0, |deepest| deepest + 1);
    let mut rows: Vec<Vec<usize>> = vec![Vec::new(); if slots.is_empty() { 0 } else { count }];
    for slot in 0..slots.len() {
        rows[layer[slot]].push(slot);
    }
    let mut place = vec![0.0; slots.len()];
    let number = |rows: &[Vec<usize>], place: &mut [f64]| {
        for row in rows {
            for (i, &slot) in row.iter().enumerate() {
                place[slot] = i as f64;
            }
        }
    };
    number(&rows, &mut place);
    // Sweep down and up: a slot moves to the mean place of its neighbours in the layer before.
    for sweep in 0..12 {
        let down = sweep % 2 == 0;
        let order: Vec<usize> = if down {
            (1..rows.len()).collect()
        } else {
            (0..rows.len().saturating_sub(1)).rev().collect()
        };
        for l in order {
            let fixed = if down { l - 1 } else { l + 1 };
            let mut keyed: Vec<(f64, usize)> = rows[l]
                .iter()
                .map(|&slot| {
                    let near: Vec<f64> = beside[slot]
                        .iter()
                        .filter(|&&other| layer[other] == fixed)
                        .map(|&other| place[other])
                        .collect();
                    let mean = if near.is_empty() {
                        place[slot]
                    } else {
                        near.iter().sum::<f64>() / near.len() as f64
                    };
                    (mean, slot)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            rows[l] = keyed.into_iter().map(|(_, slot)| slot).collect();
            number(&rows, &mut place);
        }
    }
    rows.into_iter()
        .map(|row| row.into_iter().map(|slot| slots[slot]).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layer of each node.
    fn layer_of(rows: &[Vec<Slot>], nodes: usize) -> Vec<usize> {
        (0..nodes)
            .map(|node| rows.iter().position(|row| row.contains(&Slot::Node(node))).unwrap())
            .collect()
    }

    #[test]
    fn a_node_lies_beyond_everything_it_depends_on() {
        // 3 depends on 1 and 2, which depend on 0; 4 depends on 3 and directly on 0.
        let depends = [(1, 0), (2, 0), (3, 1), (3, 2), (4, 3), (4, 0)];
        let rows = layers(5, &depends);
        assert_eq!(layer_of(&rows, 5), [0, 1, 1, 2, 3]);
        // The dependency of 4 on 0 passes layers 1 and 2, and has a place in each.
        assert!(rows[1].contains(&Slot::Bend(5)) && rows[2].contains(&Slot::Bend(5)));
        assert_eq!((rows[0].len(), rows[1].len(), rows[2].len(), rows[3].len()), (1, 3, 2, 1));
    }

    #[test]
    fn the_order_within_a_layer_follows_the_neighbours() {
        // 0 and 1 below; 2 depends on 1 and 3 depends on 0. Uncrossed, 3 comes before 2.
        let rows = layers(4, &[(2, 1), (3, 0)]);
        assert_eq!(rows[1], [Slot::Node(3), Slot::Node(2)]);
    }

    #[test]
    fn cycles_and_bad_links_do_not_hang_or_fail() {
        let rows = layers(3, &[(0, 1), (1, 2), (2, 0), (1, 1), (0, 9), (0, 1)]);
        assert_eq!(rows.iter().map(Vec::len).sum::<usize>(), 3);
        assert!(layers(0, &[]).is_empty());
    }
}
