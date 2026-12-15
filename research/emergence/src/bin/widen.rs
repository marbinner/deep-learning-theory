//! Test 6. Each command writes one complete CSV in deterministic task order.
//! Timing is separate so concurrent training never enters the benchmark.
use dlt_experiments::onset::rotated::{
    Activation, Task,
    width::{CHECKPOINTS, Labels, Schedule, Study, Trace},
};
use std::{fmt::Write, hint::black_box, thread, time::Instant};

const FIRST: u64 = 600101;
const END: u64 = FIRST + 256;
const WORKERS: usize = 16;
const PRIMARY: &[usize] = &[1024, 2048, 4096, 8192, 16384, 65536];
const TRANSFER: &[usize] = &[2048, 8192];
const SETTINGS: &[(f64, &[usize])] = &[(0.5, PRIMARY), (0.375, TRANSFER), (0.625, TRANSFER)];
const ACTIVATIONS: [Activation; 2] = [Activation::Relu, Activation::Smooth];

fn forecast(seed: u64) -> String {
    let mut out = String::new();
    for &(beta, sizes) in SETTINGS {
        let task = Task::new(seed, sizes, beta);
        for (i, n) in sizes.iter().enumerate() {
            for act in ACTIVATIONS {
                let f = task.width_prediction(i, act);
                writeln!(
                    out,
                    "{seed},{beta},{n},{},{},{},{},{},{}",
                    act.name(),
                    f.narrow,
                    f.wide,
                    f.delay,
                    f.penalty,
                    f.difference()
                )
                .unwrap();
            }
        }
    }
    out
}

fn paired(out: &mut String, study: &Study, i: usize, act: Activation, schedule: Schedule, prefix: &str) {
    let a = study.run(i, act, schedule, Labels::A);
    let b = (schedule != Schedule::Common).then(|| study.run(i, act, schedule, Labels::B));
    let mut emit = |labels: Labels, trace: &Trace| {
        for (j, &steps) in CHECKPOINTS.iter().enumerate() {
            let s = trace.scores[j];
            // Time misses are capped at the checkpoint + 1, even for intermediate horizons.
            let tenth = trace.first.min(steps + 1);
            write!(
                out,
                "{prefix},{schedule:?},{labels:?},{steps},{},{},{tenth},{},{},{}",
                trace.step, trace.hidden_step, s.gain, s.signal, s.orthogonal
            )
            .unwrap();
            if labels == Labels::A
                && let Some(second) = b.as_ref()
            {
                let v = study.noise(i, j, &a, second);
                writeln!(out, ",{},{},{}", v.signal, v.orthogonal, v.alignment).unwrap();
            } else {
                writeln!(out, ",,,").unwrap();
            }
        }
    };
    emit(Labels::A, &a);
    if let Some(second) = b.as_ref() {
        emit(Labels::B, second);
        for labels in [Labels::Mean, Labels::Switch] {
            emit(labels, &study.run(i, act, schedule, labels));
        }
    }
}

fn score(seed: u64) -> String {
    let mut out = String::new();
    for &(beta, sizes) in SETTINGS {
        let study = Study::new(seed, sizes, beta);
        for (i, n) in sizes.iter().enumerate() {
            for act in ACTIVATIONS {
                for schedule in [Schedule::Narrow, Schedule::Wide, Schedule::Common, Schedule::Matched] {
                    let prefix = format!("{seed},{beta},{n},{}", act.name());
                    paired(&mut out, &study, i, act, schedule, &prefix);
                }
            }
        }
    }
    out
}

fn clones(seed: u64) -> String {
    let mut out = String::new();
    let sizes = [1024, 65536];
    let task = Task::new(seed, &sizes, 0.5);
    for (i, n) in sizes.iter().enumerate() {
        for act in ACTIVATIONS {
            let [early, all] = task.clone_control(i, act);
            writeln!(out, "{seed},0.5,{n},{},{early},{all}", act.name()).unwrap();
        }
    }
    out
}

fn execute(first: u64, end: u64, run: fn(u64) -> String) {
    assert!(first >= FIRST && end <= END && end > first);
    for start in (first..end).step_by(WORKERS) {
        let limit = end.min(start + WORKERS as u64);
        thread::scope(|scope| {
            let jobs: Vec<_> = (start..limit).map(|s| scope.spawn(move || run(s))).collect();
            for j in jobs {
                print!("{}", j.join().unwrap());
            }
        });
        eprintln!("finished through seed {}", limit - 1);
    }
}

fn timing() {
    // Time only the two forecasts and plain fitting with data prepared.
    // Use a single thread, alternate model order by seed, consume all results.
    println!("seed,n,activation,forecasts_ns,narrow_4096_ns,wide_1024_ns,wide_4096_ns");
    let sizes = [1024, 65536];
    for seed in FIRST..FIRST + 32 {
        let task = Task::new(seed, &sizes, 0.5);
        for (i, n) in sizes.iter().enumerate() {
            for act in ACTIVATIONS {
                let start = Instant::now();
                black_box(task.width_prediction(i, act));
                let predict = start.elapsed().as_nanos();
                let narrow = || {
                    let tic = Instant::now();
                    black_box(task.fit::<8>(i, 0, act, 4096));
                    tic.elapsed().as_nanos()
                };
                let wide = |h| {
                    let tic = Instant::now();
                    black_box(task.fit::<32>(i, 0, act, h));
                    tic.elapsed().as_nanos()
                };
                let (small, short, long) = if seed.is_multiple_of(2) {
                    (narrow(), wide(1024), wide(4096))
                } else {
                    let (a, b, c) = (wide(4096), wide(1024), narrow());
                    (c, b, a)
                };
                println!("{seed},{n},{},{predict},{small},{short},{long}", act.name());
            }
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("forecast") => {
            println!("seed,beta,n,activation,t8,t32,delay,penalty,difference");
            execute(FIRST, END, forecast);
        }
        Some("score") => {
            println!(
                "seed,beta,n,activation,schedule,labels,steps,readout_step,hidden_step,tenth,gain,signal,orthogonal,variance_signal,variance_orthogonal,alignment"
            );
            execute(FIRST, END, score);
        }
        Some("clones") => {
            println!("seed,beta,n,activation,through_32,through_4096");
            execute(FIRST, FIRST + 8, clones);
        }
        Some("timing") => timing(),
        _ => panic!("usage: widen forecast | score | clones | timing"),
    }
}
