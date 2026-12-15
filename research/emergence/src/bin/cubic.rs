//! A paired design, one row per seed, sample size and bias intervention.
use dlt_experiments::onset::{Sample, bias::NAMES, cubic::paired};
use std::{fmt::Write, thread};
fn one(seed: u64, positive: bool) -> String {
    let mut out = String::new();
    let sizes = [10, 14, 18, 22].map(|i| 1 << i);
    Sample::prefixes(seed, &sizes, |n, sample| {
        let (sign, runs) = paired(sample, n);
        for (name, r) in NAMES.into_iter().zip(runs) {
            let fields = match r.diagnostic {
                Some(d) => format!("{},{},{},{},{},{}", d.drop, d.scores[0], d.scores[1], d.scores[2], d.norm, d.growth),
                None => ",,,,,".to_string(),
            };
            let [q, loss, path, fourth] = r.predictions;
            let suffix = if positive { format!(",{fourth}") } else { String::new() };
            writeln!(out, "{seed},{n},{name},{sign},{},{q},{loss},{path},{fields}{suffix}", r.time).unwrap();
        }
    });
    out
}
fn main() {
    let positive = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--positive") => true,
        _ => panic!("usage: cubic [--positive]"),
    };
    let extra = if positive { ",positive" } else { "" };
    println!(
        "seed,n,intervention,reference_force_sum,time,quadratic,risk_only,corrected,actual_drop,quadratic_drop,risk_only_drop,corrected_drop,norm,growth{extra}"
    );
    let seeds: Vec<_> = if positive { 231001..=231512 } else { 230001..=230512 }.collect();
    for chunk in seeds.chunks(8) {
        thread::scope(|scope| {
            let handles: Vec<_> = chunk.iter().map(|&seed| scope.spawn(move || one(seed, positive))).collect();
            for handle in handles {
                print!("{}", handle.join().unwrap());
            }
        });
    }
}
