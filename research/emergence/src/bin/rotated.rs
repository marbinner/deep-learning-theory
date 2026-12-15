//! Compare four random starts on each rotated task with common samples.
use dlt_experiments::onset::rotated::{Activation, STARTS, Task};
use std::{fmt::Write, thread};

fn one<const M: usize>(task: &Task, start: usize, act: Activation, sizes: &[usize], horizon: usize) -> String {
    let mut out = String::new();
    for (i, &n) in sizes.iter().enumerate() {
        let r = task.run::<M>(i, start, act, horizon);
        writeln!(
            out,
            "{},{},{n},{M},{},{start},{horizon},{},{},{},{},{},{},{},{},{},{},{},{}",
            task.seed,
            task.beta,
            act.name(),
            r.step,
            r.force_norm,
            r.margin,
            r.predicted.quadratic,
            r.predicted.positive,
            r.predicted.training,
            r.oracle,
            r.small,
            r.tenth,
            r.gain,
            r.first_change,
            r.changed
        )
        .unwrap();
    }
    out
}
fn sweep(seeds: std::ops::RangeInclusive<u64>, beta: f64, sizes: &[usize], horizon: usize) {
    for seed in seeds {
        let task = &Task::new(seed, sizes, beta);
        thread::scope(|scope| {
            let mut handles = Vec::new();
            for act in [Activation::Relu, Activation::Smooth] {
                for start in 0..STARTS {
                    handles.push(scope.spawn(move || one::<8>(task, start, act, sizes, horizon)));
                    handles.push(scope.spawn(move || one::<32>(task, start, act, sizes, horizon)));
                }
            }
            for h in handles {
                print!("{}", h.join().unwrap());
            }
        });
    }
}
fn main() {
    println!(
        "seed,beta,n,width,activation,start,horizon,step,force,margin,quadratic,positive,training,oracle,observed,tenth,gain,first_sign_change,changed_fraction"
    );
    match std::env::args().nth(1).as_deref() {
        Some("pilot") => sweep(240001..=240004, 0.5, &[16384, 262144, 4194304], 4096),
        Some("confirmation") => {
            sweep(240101..=240356, 0.5, &[1024, 16384, 262144, 4194304], 4096);
            for beta in [0.25, 0.75] {
                sweep(240101..=240356, beta, &[262144, 4194304], 4096);
            }
        }
        _ => panic!("usage: rotated pilot | confirmation"),
    }
}
