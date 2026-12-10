//! Where the nodes of a graph go when links pull their ends together and all nodes push each
//! other apart. The method and its constants follow the force simulation of D3: velocity
//! Verlet steps whose strength, `alpha`, cools from one towards zero.
//!
//! Nothing here is random, so the same graph is always laid out in the same way. A node may
//! weigh more than one, as a node that stands for a whole community does while a large graph is
//! laid out level by level (see [`crate::layout`]): it pushes as hard as that many nodes would.

use std::f64::consts::PI;

/// The length that a link wants to have.
pub const LENGTH: f64 = 95.0;
/// How strongly two nodes repel each other; the force falls with the distance.
const CHARGE: f64 = 620.0;
/// How strongly every node is drawn towards the middle, which keeps separate parts together.
const GRAVITY: f64 = 0.045;
/// The share of its velocity that a node keeps from one step to the next.
const KEEP: f64 = 0.6;
/// Below this strength the simulation is at rest.
pub const REST: f64 = 0.002;
/// From this many nodes on, the push of nodes that are far away is taken group by group,
/// which makes a step take a time that grows little faster than the number of nodes.
const GROUPED: usize = 400;
/// A group is far away when its width, squared, is less than this share of the squared
/// distance to it.
const FAR: f64 = 0.81;
/// How many nodes a square holds before it is divided, and how often it can be divided.
const BUCKET: usize = 8;
const DEPTH: usize = 24;
/// From this many nodes on, the push on the nodes is worked out on several threads, where
/// there are any: when the site is built. Each node's push is a sum of its own, so the result
/// does not depend on how many threads there are.
const SHARED: usize = 8000;

/// From node `a` to node `b`. Two nodes in one place are pushed apart in a direction that
/// depends on which nodes they are.
fn apart(at: &[(f64, f64)], a: usize, b: usize) -> (f64, f64) {
    let (dx, dy) = (at[b].0 - at[a].0, at[b].1 - at[a].1);
    if dx != 0.0 || dy != 0.0 {
        return (dx, dy);
    }
    let angle = (a.min(b) * at.len() + a.max(b)) as f64;
    let sign = if a < b { 1e-3 } else { -1e-3 };
    (angle.cos() * sign, angle.sin() * sign)
}

/// How strongly a node at the given offset pushes, for each unit of the offset.
pub fn push(dx: f64, dy: f64, alpha: f64) -> f64 {
    CHARGE * alpha / (dx * dx + dy * dy).max(25.0)
}

/// A square of the plane with the nodes in it: how much they weigh, and the sum of their places
/// times their weights. A square with more nodes than `BUCKET` is divided into four.
struct Cell {
    x: f64,
    y: f64,
    half: f64,
    depth: usize,
    weight: f64,
    sum: (f64, f64),
    /// The first of its four parts, or zero while it is not divided.
    child: usize,
    /// The first node in it, counted from one, or zero. `Tree::next` leads to the others.
    first: usize,
    count: usize,
}

impl Cell {
    fn new(x: f64, y: f64, half: f64, depth: usize) -> Cell {
        Cell {
            x,
            y,
            half,
            depth,
            weight: 0.0,
            sum: (0.0, 0.0),
            child: 0,
            first: 0,
            count: 0,
        }
    }

    /// Counts a node of the given weight at the given place among its nodes.
    fn take(&mut self, at: (f64, f64), weight: f64) {
        self.weight += weight;
        self.sum.0 += at.0 * weight;
        self.sum.1 += at.1 * weight;
    }

    fn part(&self, at: (f64, f64)) -> usize {
        self.child + usize::from(at.0 >= self.x) + 2 * usize::from(at.1 >= self.y)
    }
}

/// The nodes sorted into squares within squares, as in the method of Barnes and Hut. The same
/// tree finds the nodes in a part of the plane, such as the part that the reader sees.
pub struct Tree {
    cells: Vec<Cell>,
    next: Vec<usize>,
    /// What each node weighs; empty when every node weighs one.
    weight: Vec<f64>,
}

impl Tree {
    /// The tree of nodes that weigh one each.
    pub fn new(at: &[(f64, f64)]) -> Tree {
        Tree::weighted(at, &[])
    }

    /// The tree of nodes with the given weights; with none, each weighs one.
    pub fn weighted(at: &[(f64, f64)], weight: &[f64]) -> Tree {
        let (mut left, mut top, mut right, mut bottom) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for &(x, y) in at {
            (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
        }
        if at.is_empty() {
            (left, top, right, bottom) = (0.0, 0.0, 0.0, 0.0);
        }
        let half = ((right - left).max(bottom - top) / 2.0).max(1.0) * 1.001;
        let mut tree = Tree {
            cells: vec![Cell::new((left + right) / 2.0, (top + bottom) / 2.0, half, 0)],
            next: vec![0; at.len()],
            weight: weight.to_vec(),
        };
        for i in 0..at.len() {
            let weight = tree.weight_of(i);
            let mut c = 0;
            loop {
                tree.cells[c].take(at[i], weight);
                if tree.cells[c].child == 0 {
                    tree.keep(c, i);
                    if tree.cells[c].count > BUCKET && tree.cells[c].depth < DEPTH {
                        tree.divide(at, c);
                    }
                    break;
                }
                c = tree.cells[c].part(at[i]);
            }
        }
        tree
    }

    fn weight_of(&self, i: usize) -> f64 {
        self.weight.get(i).copied().unwrap_or(1.0)
    }

    /// Calls `each` with every node in the rectangle from `low` to `high`, and with some near
    /// it: those that share a square of the tree with one in it.
    pub fn within(&self, low: (f64, f64), high: (f64, f64), mut each: impl FnMut(usize)) {
        let mut todo = vec![0];
        while let Some(c) = todo.pop() {
            let cell = &self.cells[c];
            if cell.count == 0 && cell.child == 0 {
                continue;
            }
            let (x, y, half) = (cell.x, cell.y, cell.half);
            if x + half < low.0 || x - half > high.0 || y + half < low.1 || y - half > high.1 {
                continue;
            }
            if cell.child != 0 {
                todo.extend(cell.child..cell.child + 4);
                continue;
            }
            let mut node = cell.first;
            while node != 0 {
                each(node - 1);
                node = self.next[node - 1];
            }
        }
    }

    /// Puts node `i` on the list of the square `c`.
    fn keep(&mut self, c: usize, i: usize) {
        self.next[i] = self.cells[c].first;
        self.cells[c].first = i + 1;
        self.cells[c].count += 1;
    }

    fn divide(&mut self, at: &[(f64, f64)], c: usize) {
        let (x, y, half, depth) = (self.cells[c].x, self.cells[c].y, self.cells[c].half / 2.0, self.cells[c].depth + 1);
        let child = self.cells.len();
        for (dx, dy) in [(-half, -half), (half, -half), (-half, half), (half, half)] {
            self.cells.push(Cell::new(x + dx, y + dy, half, depth));
        }
        let mut node = std::mem::take(&mut self.cells[c].first);
        self.cells[c].child = child;
        self.cells[c].count = 0;
        while node != 0 {
            let i = node - 1;
            node = self.next[i];
            let part = self.cells[c].part(at[i]);
            let weight = self.weight_of(i);
            self.cells[part].take(at[i], weight);
            self.keep(part, i);
        }
        for part in child..child + 4 {
            if self.cells[part].count > BUCKET && self.cells[part].depth < DEPTH {
                self.divide(at, part);
            }
        }
    }

    /// What all other nodes together add to the velocity of node `a`. `todo` is working space.
    fn push_on(&self, at: &[(f64, f64)], a: usize, alpha: f64, todo: &mut Vec<usize>) -> (f64, f64) {
        let (x, y) = at[a];
        let (mut vx, mut vy) = (0.0, 0.0);
        todo.clear();
        todo.push(0);
        while let Some(c) = todo.pop() {
            let cell = &self.cells[c];
            if cell.weight == 0.0 {
                continue;
            }
            if cell.child == 0 {
                let mut node = cell.first;
                while node != 0 {
                    let b = node - 1;
                    node = self.next[b];
                    if b != a {
                        let (dx, dy) = apart(at, a, b);
                        let push = self.weight_of(b) * push(dx, dy, alpha);
                        vx -= dx * push;
                        vy -= dy * push;
                    }
                }
                continue;
            }
            // A square that the node is not in, and that is small for its distance, pushes
            // as one node with the weight of all of its nodes, from the middle of them.
            let outside = (x - cell.x).abs() > cell.half || (y - cell.y).abs() > cell.half;
            let (dx, dy) = (cell.sum.0 / cell.weight - x, cell.sum.1 / cell.weight - y);
            if outside && 4.0 * cell.half * cell.half < FAR * (dx * dx + dy * dy) {
                let push = cell.weight * push(dx, dy, alpha);
                vx -= dx * push;
                vy -= dy * push;
            } else {
                todo.extend(cell.child..cell.child + 4);
            }
        }
        (vx, vy)
    }
}

pub struct Simulation {
    pub at: Vec<(f64, f64)>,
    velocity: Vec<(f64, f64)>,
    /// A node that the reader holds stays where it was put.
    held: Vec<bool>,
    links: Vec<(usize, usize)>,
    /// The length that each link wants to have.
    length: Vec<f64>,
    degree: Vec<f64>,
    /// What each node weighs: how many nodes it pushes as. Empty when every node weighs one.
    weight: Vec<f64>,
    pub alpha: f64,
    /// The share of its strength that the simulation loses with each step.
    decay: f64,
}

impl Simulation {
    /// The nodes start on a spiral, each new one a golden angle further round, which spreads
    /// them evenly. Links to a node that does not exist, and from a node to itself, are dropped.
    pub fn new(nodes: usize, links: &[(usize, usize)]) -> Simulation {
        let links: Vec<(usize, usize, f64)> = links.iter().map(|&(a, b)| (a, b, LENGTH)).collect();
        Simulation::weighted(&vec![1.0; nodes], &links)
    }

    /// Nodes with the given weights, and links that each want the given length.
    pub fn weighted(weight: &[f64], links: &[(usize, usize, f64)]) -> Simulation {
        let nodes = weight.len();
        let at = (0..nodes)
            .map(|i| {
                let radius = 12.0 * (0.5 + i as f64).sqrt();
                let angle = i as f64 * PI * (3.0 - 5f64.sqrt());
                (radius * angle.cos(), radius * angle.sin())
            })
            .collect();
        let kept: Vec<(usize, usize, f64)> = links
            .iter()
            .copied()
            .filter(|&(a, b, _)| a != b && a < nodes && b < nodes)
            .collect();
        let mut degree = vec![0.0; nodes];
        for &(a, b, _) in &kept {
            degree[a] += 1.0;
            degree[b] += 1.0;
        }
        Simulation {
            at,
            velocity: vec![(0.0, 0.0); nodes],
            held: vec![false; nodes],
            links: kept.iter().map(|&(a, b, _)| (a, b)).collect(),
            length: kept.iter().map(|&(_, _, length)| length).collect(),
            degree,
            weight: if weight.iter().all(|&w| w == 1.0) {
                Vec::new()
            } else {
                weight.to_vec()
            },
            alpha: 1.0,
            decay: 0.0228,
        }
    }

    /// Puts the nodes where an earlier layout left them, at rest.
    pub fn place(&mut self, at: &[(f64, f64)]) {
        for (node, &position) in self.at.iter_mut().zip(at) {
            *node = position;
        }
        self.alpha = 0.0;
    }

    /// Gives the simulation the strength `alpha` and has it come to rest in `steps` steps: less
    /// strength and fewer steps for nodes that are near their places already.
    pub fn warm(&mut self, alpha: f64, steps: usize) {
        self.alpha = alpha.max(REST);
        self.decay = 1.0 - (REST / self.alpha).powf(1.0 / steps.max(1) as f64);
    }

    pub fn resting(&self) -> bool {
        self.alpha < REST
    }

    /// Holds a node at a place and warms the simulation, so that the others follow.
    pub fn hold(&mut self, node: usize, x: f64, y: f64) {
        if node < self.at.len() && x.is_finite() && y.is_finite() {
            self.at[node] = (x, y);
            self.velocity[node] = (0.0, 0.0);
            self.held[node] = true;
            self.alpha = self.alpha.max(0.3);
        }
    }

    pub fn release(&mut self, node: usize) {
        if node < self.at.len() {
            self.held[node] = false;
        }
    }

    pub fn step(&mut self) {
        self.advance(self.at.len() >= GROUPED);
    }

    /// One step. With `grouped`, the push of far nodes is taken group by group.
    fn advance(&mut self, grouped: bool) {
        self.advance_on(grouped, threads(self.at.len()));
    }

    /// One step, with the push worked out on the given number of threads.
    fn advance_on(&mut self, grouped: bool, threads: usize) {
        let n = self.at.len();
        // Cooling: unless the simulation was warmed otherwise, the strength falls to a
        // thousandth in 300 steps.
        self.alpha -= self.alpha * self.decay;
        let alpha = self.alpha;
        // Links are springs. A node with many links is moved less by each of them.
        for (&(a, b), &wanted) in self.links.iter().zip(&self.length) {
            let dx = self.at[b].0 + self.velocity[b].0 - self.at[a].0 - self.velocity[a].0;
            let dy = self.at[b].1 + self.velocity[b].1 - self.at[a].1 - self.velocity[a].1;
            let length = (dx * dx + dy * dy).sqrt().max(1e-6);
            let pull = (length - wanted) / length * alpha / self.degree[a].min(self.degree[b]);
            let share = self.degree[a] / (self.degree[a] + self.degree[b]);
            self.velocity[b].0 -= dx * pull * share;
            self.velocity[b].1 -= dy * pull * share;
            self.velocity[a].0 += dx * pull * (1.0 - share);
            self.velocity[a].1 += dy * pull * (1.0 - share);
        }
        // Every pair of nodes repels. In a large graph the nodes far from a node are taken
        // group by group.
        if !grouped {
            let weight = |i: usize| self.weight.get(i).copied().unwrap_or(1.0);
            for a in 0..n {
                for b in a + 1..n {
                    let (dx, dy) = apart(&self.at, a, b);
                    let push = push(dx, dy, alpha);
                    let (wa, wb) = (weight(a), weight(b));
                    self.velocity[a].0 -= dx * push * wb;
                    self.velocity[a].1 -= dy * push * wb;
                    self.velocity[b].0 += dx * push * wa;
                    self.velocity[b].1 += dy * push * wa;
                }
            }
        } else {
            let tree = Tree::weighted(&self.at, &self.weight);
            let at = &self.at;
            let pushes = |part: &mut [(f64, f64)], first: usize| {
                let mut todo = Vec::with_capacity(4 * DEPTH);
                for (k, velocity) in part.iter_mut().enumerate() {
                    let (vx, vy) = tree.push_on(at, first + k, alpha, &mut todo);
                    velocity.0 += vx;
                    velocity.1 += vy;
                }
            };
            if threads > 1 {
                let share = n.div_ceil(threads);
                std::thread::scope(|scope| {
                    for (k, part) in self.velocity.chunks_mut(share).enumerate() {
                        scope.spawn(move || pushes(part, k * share));
                    }
                });
            } else {
                pushes(&mut self.velocity, 0);
            }
        }
        for i in 0..n {
            if self.held[i] {
                self.velocity[i] = (0.0, 0.0);
                continue;
            }
            self.velocity[i].0 -= self.at[i].0 * GRAVITY * alpha;
            self.velocity[i].1 -= self.at[i].1 * GRAVITY * alpha;
            self.velocity[i].0 *= KEEP;
            self.velocity[i].1 *= KEEP;
            self.at[i].0 += self.velocity[i].0;
            self.at[i].1 += self.velocity[i].1;
        }
    }

    /// Steps until the simulation is at rest.
    pub fn settle(&mut self) {
        while !self.resting() {
            self.step();
        }
    }
}

/// How many threads share the work of a step on `n` nodes: one in the browser and for a small
/// graph, and for a large graph as many as the machine has, up to eight.
fn threads(n: usize) -> usize {
    if cfg!(target_arch = "wasm32") || n < SHARED {
        return 1;
    }
    std::thread::available_parallelism().map_or(1, |count| count.get().min(8))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
        ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
    }

    #[test]
    fn linked_nodes_end_up_closer_than_unlinked_ones() {
        // Two triangles joined by one link.
        let links = [(0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3), (2, 3)];
        let mut simulation = Simulation::new(6, &links);
        simulation.settle();
        let at = &simulation.at;
        assert!(at.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
        let within = distance(at[0], at[1]).max(distance(at[4], at[5]));
        let across = distance(at[0], at[4]).min(distance(at[1], at[5]));
        assert!(within < across, "within {within}, across {across}");
        // No two nodes sit on top of each other.
        for a in 0..6 {
            for b in a + 1..6 {
                assert!(distance(at[a], at[b]) > 15.0);
            }
        }
    }

    #[test]
    fn the_layout_is_the_same_every_time_and_survives_odd_input() {
        let links = [(0, 1), (1, 1), (2, 9), (0, 2)];
        let run = || {
            let mut simulation = Simulation::new(4, &links);
            simulation.settle();
            simulation.at
        };
        assert_eq!(run(), run());
        let mut empty = Simulation::new(0, &[]);
        empty.settle();
        let mut alone = Simulation::new(1, &[]);
        alone.settle();
        assert!(alone.at[0].0.abs() < 20.0 && alone.at[0].1.abs() < 20.0);
    }

    /// Places that look random and are the same every time.
    pub(crate) fn scattered(nodes: usize, width: f64) -> Vec<(f64, f64)> {
        let mut state = 12345u64;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((state >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * width
        };
        (0..nodes).map(|_| (next(), next())).collect()
    }

    #[test]
    fn far_nodes_taken_group_by_group_push_as_they_do_one_by_one() {
        let mut at = scattered(1500, 2400.0);
        // Nodes in one place, which the tree must not divide for ever.
        for place in at.iter_mut().take(20) {
            *place = (7.0, -3.0);
        }
        // Some nodes weigh more than one, as communities do while a graph is laid out.
        let weight: Vec<f64> = (0..1500).map(|i| if i % 7 == 0 { 3.0 } else { 1.0 }).collect();
        let tree = Tree::weighted(&at, &weight);
        assert_eq!(tree.cells[0].weight, weight.iter().sum::<f64>());
        let mut todo = Vec::new();
        // The error for each node, set against the size of the push on an average node.
        let (mut worst, mut error, mut size) = (0.0f64, 0.0, 0.0);
        for a in 0..at.len() {
            let grouped = tree.push_on(&at, a, 1.0, &mut todo);
            let mut exact = (0.0, 0.0);
            for b in (0..at.len()).filter(|&b| b != a) {
                let (dx, dy) = apart(&at, a, b);
                exact.0 -= dx * push(dx, dy, 1.0) * weight[b];
                exact.1 -= dy * push(dx, dy, 1.0) * weight[b];
            }
            worst = worst.max(distance(grouped, exact));
            error += distance(grouped, exact);
            size += distance(exact, (0.0, 0.0));
        }
        assert!(error < 0.01 * size, "mean error {}, mean push {}", error / 1500.0, size / 1500.0);
        assert!(worst < 0.05 * size / 1500.0, "worst error {worst}, mean push {}", size / 1500.0);
    }

    #[test]
    fn the_tree_finds_the_nodes_in_a_rectangle() {
        let at = scattered(3000, 1000.0);
        let tree = Tree::new(&at);
        let (low, high) = ((-100.0, 50.0), (220.0, 130.0));
        let mut found = Vec::new();
        tree.within(low, high, |i| found.push(i));
        let inside = |p: (f64, f64)| p.0 >= low.0 && p.0 <= high.0 && p.1 >= low.1 && p.1 <= high.1;
        // Every node inside is found, and none twice; what else is found lies near.
        assert!(at.iter().enumerate().all(|(i, &p)| !inside(p) || found.contains(&i)));
        let mut once = found.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), found.len());
        let inner = at.iter().filter(|&&p| inside(p)).count();
        assert!(inner > 50 && found.len() < 3 * inner, "{inner} inside, {} found", found.len());
        let mut none = Vec::new();
        Tree::new(&[]).within(low, high, |i| none.push(i));
        assert!(none.is_empty());
    }

    #[test]
    fn a_large_graph_is_laid_out_alike_either_way_and_the_same_every_time() {
        // A ring of 600 nodes with a spoke from every tenth node to the first.
        let nodes = 600;
        let mut links: Vec<(usize, usize)> = (0..nodes).map(|i| (i, (i + 1) % nodes)).collect();
        links.extend((10..nodes).step_by(10).map(|i| (0, i)));
        let run = |grouped: bool| {
            let mut simulation = Simulation::new(nodes, &links);
            while !simulation.resting() {
                simulation.advance(grouped);
            }
            simulation.at
        };
        // The length of a link of the ring in the middle of all of them.
        let typical = |at: &[(f64, f64)]| {
            let mut lengths: Vec<f64> = (0..nodes).map(|i| distance(at[i], at[(i + 1) % nodes])).collect();
            lengths.sort_by(|a, b| a.partial_cmp(b).unwrap());
            lengths[nodes / 2]
        };
        let at = run(true);
        assert_eq!(at, run(true));
        assert!(at.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
        let (grouped, exact) = (typical(&at), typical(&run(false)));
        assert!((grouped / exact - 1.0).abs() < 0.1, "grouped {grouped}, exact {exact}");
        // No two nodes share a place.
        let mut sorted = at.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!(sorted.windows(2).all(|pair| distance(pair[0], pair[1]) > 1.0));
        // A graph of this size takes the grouped way by itself.
        let mut simulation = Simulation::new(nodes, &links);
        simulation.settle();
        assert_eq!(simulation.at, at);
    }

    #[test]
    fn a_step_on_many_threads_is_the_step_on_one() {
        let nodes = SHARED + 500;
        let links: Vec<(usize, usize)> = (0..nodes).map(|i| (i, (i * 7 + 1) % nodes)).collect();
        let mut shared = Simulation::new(nodes, &links);
        let mut alone = Simulation::new(nodes, &links);
        for _ in 0..3 {
            shared.advance_on(true, 5);
            alone.advance_on(true, 1);
        }
        assert_eq!(shared.at, alone.at);
    }

    #[test]
    fn a_warmed_simulation_comes_to_rest_in_the_steps_it_was_given() {
        let mut simulation = Simulation::new(5, &[(0, 1), (1, 2), (2, 3), (3, 4)]);
        simulation.settle();
        simulation.warm(0.3, 40);
        let mut steps = 0;
        while !simulation.resting() {
            simulation.step();
            steps += 1;
        }
        assert!((39..=41).contains(&steps), "{steps}");
    }

    #[test]
    fn a_held_node_stays_and_the_others_follow() {
        let mut simulation = Simulation::new(3, &[(0, 1), (1, 2)]);
        simulation.settle();
        simulation.hold(0, 400.0, 0.0);
        assert!(!simulation.resting());
        simulation.settle();
        assert_eq!(simulation.at[0], (400.0, 0.0));
        assert!(simulation.at[1].0 > 150.0, "{:?}", simulation.at);
        simulation.hold(7, 0.0, 0.0);
        simulation.hold(1, f64::NAN, 0.0);
        simulation.release(7);
    }
}
