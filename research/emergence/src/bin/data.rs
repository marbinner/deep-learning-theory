//! A paired design, one row per seed, sample size bias intervention and risk scale.
use dlt_experiments::onset::{
    Sample,
    bias::NAMES,
    data::{LEVELS, paired},
};
use std::{fmt::Write, thread};
fn one(seed: u64) -> String {
    let mut out = String::new();
    let sizes = [10, 14, 18, 22].map(|i| 1 << i);
    Sample::prefixes(seed, &sizes, |n, sample| {
        for (name, outcomes) in NAMES.into_iter().zip(paired(sample, n)) {
            for (level, r) in LEVELS.into_iter().zip(outcomes) {
                let pred = r.prediction;
                writeln!(
                    out,
                    "{seed},{n},{name},{level},{},{},{},{}",
                    r.observed, pred.anchored, pred.unanchored, pred.training
                )
                .unwrap();
            }
        }
    });
    out
}
fn main() {
    println!("seed,n,intervention,scale,time,anchored,unanchored,training");
    let seeds: Vec<_> = (220001..=220512).collect();
    for chunk in seeds.chunks(8) {
        thread::scope(|scope| {
            let handles: Vec<_> = chunk.iter().map(|&seed| scope.spawn(move || one(seed))).collect();
            for handle in handles {
                print!("{}", handle.join().unwrap());
            }
        });
    }
}
