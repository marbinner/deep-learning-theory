//! Where the nodes of a graph go when links pull their ends together and all nodes push each
//! other apart. The method and its constants follow the force simulation of D3: velocity
//! Verlet steps whose strength, `alpha`, cools from one towards zero.
//!
//! Nothing here is random, so the same graph is always laid out in the same way.

use std::f64::consts::PI;

/// The length that a link wants to have.
const LENGTH: f64 = 95.0;
/// How strongly two nodes repel each other; the force falls with the distance.
const CHARGE: f64 = 620.0;
/// How strongly every node is drawn towards the middle, which keeps separate parts together.
const GRAVITY: f64 = 0.045;
/// The share of its velocity that a node keeps from one step to the next.
const KEEP: f64 = 0.6;
/// Below this strength the simulation is at rest.
pub const REST: f64 = 0.002;

pub struct Simulation {
    pub at: Vec<(f64, f64)>,
    velocity: Vec<(f64, f64)>,
    /// A node that the reader holds stays where it was put.
    held: Vec<bool>,
    links: Vec<(usize, usize)>,
    degree: Vec<f64>,
    pub alpha: f64,
}

impl Simulation {
    /// The nodes start on a spiral, each new one a golden angle further round, which spreads
    /// them evenly. Links to a node that does not exist, and from a node to itself, are dropped.
    pub fn new(nodes: usize, links: &[(usize, usize)]) -> Simulation {
        let at = (0..nodes)
            .map(|i| {
                let radius = 12.0 * (0.5 + i as f64).sqrt();
                let angle = i as f64 * PI * (3.0 - 5f64.sqrt());
                (radius * angle.cos(), radius * angle.sin())
            })
            .collect();
        let links: Vec<(usize, usize)> = links.iter().copied().filter(|&(a, b)| a != b && a < nodes && b < nodes).collect();
        let mut degree = vec![0.0; nodes];
        for &(a, b) in &links {
            degree[a] += 1.0;
            degree[b] += 1.0;
        }
        Simulation {
            at,
            velocity: vec![(0.0, 0.0); nodes],
            held: vec![false; nodes],
            links,
            degree,
            alpha: 1.0,
        }
    }

    /// Puts the nodes where an earlier layout left them, at rest.
    pub fn place(&mut self, at: &[(f64, f64)]) {
        for (node, &position) in self.at.iter_mut().zip(at) {
            *node = position;
        }
        self.alpha = 0.0;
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
        let n = self.at.len();
        // Cooling: the strength falls to a thousandth in 300 steps.
        self.alpha -= self.alpha * 0.0228;
        let alpha = self.alpha;
        // Links are springs. A node with many links is moved less by each of them.
        for &(a, b) in &self.links {
            let dx = self.at[b].0 + self.velocity[b].0 - self.at[a].0 - self.velocity[a].0;
            let dy = self.at[b].1 + self.velocity[b].1 - self.at[a].1 - self.velocity[a].1;
            let length = (dx * dx + dy * dy).sqrt().max(1e-6);
            let pull = (length - LENGTH) / length * alpha / self.degree[a].min(self.degree[b]);
            let share = self.degree[a] / (self.degree[a] + self.degree[b]);
            self.velocity[b].0 -= dx * pull * share;
            self.velocity[b].1 -= dy * pull * share;
            self.velocity[a].0 += dx * pull * (1.0 - share);
            self.velocity[a].1 += dy * pull * (1.0 - share);
        }
        // Every pair of nodes repels.
        for a in 0..n {
            for b in a + 1..n {
                let mut dx = self.at[b].0 - self.at[a].0;
                let mut dy = self.at[b].1 - self.at[a].1;
                if dx == 0.0 && dy == 0.0 {
                    // Two nodes in one place are pushed apart in a direction that depends on
                    // which nodes they are.
                    let angle = (a * n + b) as f64;
                    (dx, dy) = (angle.cos() * 1e-3, angle.sin() * 1e-3);
                }
                let push = CHARGE * alpha / (dx * dx + dy * dy).max(25.0);
                self.velocity[a].0 -= dx * push;
                self.velocity[a].1 -= dy * push;
                self.velocity[b].0 += dx * push;
                self.velocity[b].1 += dy * push;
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
