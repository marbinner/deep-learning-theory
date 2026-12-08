//! The graph of notes: where its nodes go, and how it is drawn.
//!
//! The site uses this crate when it is built, for the picture of the whole graph, for the
//! neighbourhood of each page and for the map of dependencies between statements. The reader's
//! browser uses the same force simulation, compiled to WebAssembly, when a node of the whole
//! graph is dragged. The crate has no dependencies.

pub mod draw;
pub mod force;
pub mod layered;

use std::cell::RefCell;
use std::fmt::Write as _;

use force::Simulation;

thread_local! {
    /// The simulation that the page is showing.
    static LIVE: RefCell<Option<Simulation>> = const { RefCell::new(None) };
}

/// The places of the nodes as text: `x,y` for each node, with spaces between.
pub fn places(at: &[(f64, f64)]) -> String {
    let mut out = String::new();
    for (i, (x, y)) in at.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{x:.1},{y:.1}");
    }
    out
}

fn pair<T: std::str::FromStr>(text: &str, between: char) -> Result<(T, T), String> {
    let bad = || format!("expected two values with `{between}` between them, found `{text}`");
    let (a, b) = text.split_once(between).ok_or_else(bad)?;
    Ok((a.parse().map_err(|_| bad())?, b.parse().map_err(|_| bad())?))
}

/// Answers a request from the page. The first line is the command.
///
/// - `start`, then a line with the places of the nodes and a line with the links as `a-b`:
///   takes over a graph as it was laid out when the site was built.
/// - `step`, then a number: advances the simulation by at most that many steps and answers
///   with `rest` or `move` on one line and the places on the next.
/// - `hold`, then `node x y`: holds a node at a place, as while the reader drags it.
/// - `release`, then a node: lets it go.
pub fn respond(request: &str) -> Result<String, String> {
    let mut lines = request.lines();
    let command = lines.next().unwrap_or("").trim();
    let mut line = || lines.next().unwrap_or("").trim();
    LIVE.with_borrow_mut(|live| {
        if command == "start" {
            let at: Vec<(f64, f64)> = line().split_whitespace().map(|text| pair(text, ',')).collect::<Result<_, _>>()?;
            let links: Vec<(usize, usize)> = line().split_whitespace().map(|text| pair(text, '-')).collect::<Result<_, _>>()?;
            if at.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) {
                return Err("a place is not a number".to_string());
            }
            let mut simulation = Simulation::new(at.len(), &links);
            simulation.place(&at);
            *live = Some(simulation);
            return Ok(String::new());
        }
        let simulation = live.as_mut().ok_or("no graph has been started")?;
        match command {
            "step" => {
                let steps: usize = line().parse().map_err(|_| "expected a number of steps")?;
                for _ in 0..steps.min(100) {
                    if simulation.resting() {
                        break;
                    }
                    simulation.step();
                }
                let state = if simulation.resting() { "rest" } else { "move" };
                Ok(format!("{state}\n{}", places(&simulation.at)))
            }
            "hold" => {
                let mut parts = line().split_whitespace();
                let mut number = || parts.next().and_then(|text| text.parse::<f64>().ok()).ok_or("expected `node x y`");
                let (node, x, y) = (number()?, number()?, number()?);
                simulation.hold(node as usize, x, y);
                Ok(String::new())
            }
            "release" => {
                simulation.release(line().parse().map_err(|_| "expected a node")?);
                Ok(String::new())
            }
            other => Err(format!("unknown graph command `{other}`")),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_graph_is_taken_over_dragged_and_comes_to_rest() {
        assert_eq!(respond("step\n5").unwrap_err(), "no graph has been started");
        assert_eq!(respond("start\n0,0 60,0 120.5,-3\n0-1 1-2"), Ok(String::new()));
        // As it was laid out, it is at rest and nothing moves.
        assert_eq!(respond("step\n10").unwrap(), "rest\n0.0,0.0 60.0,0.0 120.5,-3.0");
        respond("hold\n0 -300 40").unwrap();
        let moving = respond("step\n3").unwrap();
        assert!(moving.starts_with("move\n-300.0,40.0 "), "{moving}");
        respond("release\n0").unwrap();
        let mut last = String::new();
        for _ in 0..200 {
            last = respond("step\n100").unwrap();
            if last.starts_with("rest") {
                break;
            }
        }
        assert!(last.starts_with("rest\n"), "{last}");
        assert_eq!(last.lines().nth(1).unwrap().split(' ').count(), 3);
    }

    #[test]
    fn a_request_that_makes_no_sense_is_refused() {
        assert!(respond("start\n0,0 x,1\n").unwrap_err().contains("expected two values"));
        assert!(respond("start\n0,0 1,1\n0+1").unwrap_err().contains("expected two values"));
        assert!(respond("start\n0,0 inf,1\n").unwrap_err().contains("not a number"));
        respond("start\n0,0 1,1\n0-1").unwrap();
        assert!(respond("hold\n0 1").unwrap_err().contains("expected `node x y`"));
        assert!(respond("spin").unwrap_err().contains("unknown graph command"));
        // A node that does not exist is ignored.
        respond("hold\n9 1 1").unwrap();
        respond("release\n9").unwrap();
    }
}
