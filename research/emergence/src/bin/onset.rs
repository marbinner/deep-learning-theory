//! Dump both thresholds for every paired trial of the preregistered grid.
use dlt_experiments::onset::{Sample, compare};
use std::fmt::Write;
use std::thread;

fn one(seed: u64) -> String {
    let mut out = String::new();
    let sizes = [10, 12, 14, 16, 18, 20, 22].map(|k| 1 << k);
    Sample::prefixes(seed, &sizes, |n, s| {
        for (name, r) in ["shrinking", "fixed"].into_iter().zip(compare(n, s)) {
            writeln!(
                out,
                "{seed},{n},{name},{},{},{},{},{}",
                r.level, r.observed, r.projected, r.expected, r.affine
            )
            .unwrap();
        }
    });
    out
}
fn main() {
    println!("seed,n,rule,level,observed,projected,expected,affine");
    let seeds: Vec<_> = (200001..=200512).chain(201001..=201512).collect();
    for chunk in seeds.chunks(8) {
        thread::scope(|scope| {
            let handles: Vec<_> = chunk.iter().map(|&seed| scope.spawn(move || one(seed))).collect();
            for h in handles {
                print!("{}", h.join().unwrap());
            }
        });
    }
}
