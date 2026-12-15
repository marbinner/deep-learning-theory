//! A paired design, one row per seed, sample size and bias intervention.
use dlt_experiments::onset::{
    Sample,
    bias::{NAMES, paired},
};
use std::{fmt::Write, thread};
fn one(seed: u64) -> String {
    let mut out = String::new();
    let sizes = [10, 14, 18, 22].map(|i| 1 << i);
    Sample::prefixes(seed, &sizes, |n, sample| {
        let (runs, residual) = paired(sample, n);
        let valid = residual.is_some() as u8;
        let max_derivative = residual.map(|x| x.to_string()).unwrap_or_default();
        for (name, r) in NAMES.into_iter().zip(runs) {
            let prediction = r.forecast.map(|x| x.to_string()).unwrap_or_default();
            writeln!(
                out,
                "{seed},{n},{name},{},{prediction},{},{},{},{valid},{max_derivative}",
                r.time, r.norm_squared, r.gradient_squared, r.contrast_squared
            )
            .unwrap();
        }
    });
    out
}
fn main() {
    println!("seed,n,intervention,time,forecast,bias_squared,gradient_squared,contrast_squared,valid,max_derivative");
    let seeds: Vec<_> = (210001..=210512).collect();
    for chunk in seeds.chunks(8) {
        thread::scope(|scope| {
            let handles: Vec<_> = chunk.iter().map(|&seed| scope.spawn(move || one(seed))).collect();
            for handle in handles {
                print!("{}", handle.join().unwrap());
            }
        });
    }
}
