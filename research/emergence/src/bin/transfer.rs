//! Test 7. Run the forecast separately from training and scoring.
use dlt_experiments::onset::rotated::{
    Activation,
    width::{
        CHECKPOINTS, Labels, Trace,
        transfer::{ARMS, SIZES, TARGETS, Transfer},
    },
};
use std::{fmt::Write, hint::black_box, thread, time::Instant};

const FIRST: u64 = 970101;
const COUNT: usize = 256;
const WORKERS: usize = 16;

fn forecast(seed: u64) -> String {
    let mut out = String::new();
    for target in TARGETS {
        let data = Transfer::new(seed, target);
        for (i, &n) in SIZES.iter().enumerate() {
            for arm in ARMS {
                let f = data.study.task.transfer_forecast(i, arm);
                let gain = arm.gain_forecast(f.moving, n).map(|v| v.to_string()).unwrap_or_default();
                writeln!(
                    out,
                    "{seed},{target:?},{n},{arm:?},{},{},{},{},{},{},{gain}",
                    f.moving, f.raw, f.centered, f.fixed, f.diagonal, f.median
                )
                .unwrap();
            }
        }
    }
    out
}

fn score(seed: u64) -> String {
    let mut out = String::new();
    for target in TARGETS {
        let data = Transfer::new(seed, target);
        let study = &data.study;
        for (i, &n) in SIZES.iter().enumerate() {
            for arm in ARMS {
                let run = |labels| study.run(i, Activation::Smooth, arm, labels);
                let a = run(Labels::A);
                let b = run(Labels::B);
                let mut emit = |labels: Labels, trace: &Trace| {
                    for (j, &t) in CHECKPOINTS.iter().enumerate() {
                        let s = trace.scores[j];
                        let tenth = trace.first.min(t + 1);
                        let contrast = data.contrast(trace, j);
                        if ![s.gain, s.signal, s.orthogonal, contrast].iter().all(|v| v.is_finite()) {
                            eprintln!("nonfinite {seed} {target:?} {n} {arm:?} {labels:?} {t}");
                        }
                        write!(
                            out,
                            "{seed},{target:?},{n},{arm:?},{labels:?},{t},{},{},{tenth},{},{},{},{contrast}",
                            trace.step, trace.hidden_step, s.gain, s.signal, s.orthogonal
                        )
                        .unwrap();
                        if labels == Labels::A {
                            let v = study.noise(i, j, &a, &b);
                            writeln!(out, ",{},{}", v.signal, v.orthogonal).unwrap();
                        } else {
                            writeln!(out, ",,").unwrap();
                        }
                    }
                };
                emit(Labels::A, &a);
                emit(Labels::B, &b);
                emit(Labels::Switch, &run(Labels::Switch));
            }
        }
    }
    out
}

fn execute(run: fn(u64) -> String) {
    for start in (0..COUNT).step_by(WORKERS) {
        let end = COUNT.min(start + WORKERS);
        thread::scope(|scope| {
            let handles: Vec<_> = (start..end).map(|i| scope.spawn(move || run(FIRST + i as u64))).collect();
            for h in handles {
                print!("{}", h.join().unwrap());
            }
        });
        eprintln!("completed {end} seeds");
    }
}

fn timing() {
    println!("seed,target,n,forecast_ns,narrow_ns,common_ns,matched_ns");
    for seed in FIRST..FIRST + 32 {
        for target in TARGETS {
            let data = Transfer::new(seed, target);
            let task = &data.study.task;
            for (i, n) in SIZES.iter().enumerate() {
                let start = Instant::now();
                for &arm in &ARMS[..3] {
                    let f = black_box(task.transfer_forecast(i, arm));
                    black_box(arm.gain_forecast(f.moving, *n));
                }
                let forecast = start.elapsed().as_nanos();
                let mut times = [0; 3];
                for slot in 0..3 {
                    let j = (slot + seed as usize) % 3;
                    let start = Instant::now();
                    black_box(task.fit_transfer(i, ARMS[j]));
                    times[j] = start.elapsed().as_nanos();
                }
                println!("{seed},{target:?},{n},{forecast},{},{},{}", times[0], times[1], times[2]);
            }
        }
    }
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("forecast") => {
            println!("seed,target,n,arm,moving,raw,centered,fixed,diagonal,median,predicted_gain");
            execute(forecast);
        }
        Some("score") => {
            println!(
                "seed,target,n,arm,labels,steps,readout_step,hidden_step,tenth,gain,signal,orthogonal,contrast,variance_signal,variance_orthogonal"
            );
            execute(score);
        }
        Some("timing") => timing(),
        _ => panic!("usage: transfer forecast | score | timing"),
    }
}
