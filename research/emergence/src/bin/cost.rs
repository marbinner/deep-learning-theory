//! Single-thread replay of the primary Test 5 comparison. The number of
//! updates comes from the prior run, never from a timed population query.
use dlt_experiments::onset::rotated::{Activation, STARTS, Task};
use std::{
    collections::BTreeMap,
    hint::black_box,
    io::{self, BufRead},
    time::Instant,
};

const LIMIT: usize = 4096;

fn main() {
    let mut inputs = BTreeMap::new();
    for line in io::stdin().lock().lines().skip(1) {
        let line = line.unwrap();
        let f: Vec<_> = line.split(',').collect();
        assert_eq!(f.len(), 19);
        if f[1] != "0.5" || f[2] != "262144" || f[3] != "8" {
            continue;
        }
        let num = |i: usize| f[i].parse::<usize>().unwrap();
        let group = inputs.entry((num(0), f[4].to_string())).or_insert([None; STARTS]);
        assert!(group[num(5)].replace((num(11), num(15))).is_none());
    }
    assert_eq!(inputs.len(), 512);
    println!("seed,activation,selected,forecast_ns,chosen_ns,random_ns,chosen_steps,random_steps");
    let warm = Task::new(240004, &[262144], 0.5);
    for act in [Activation::Relu, Activation::Smooth] {
        black_box(warm.select::<8>(0, act, LIMIT));
        black_box(warm.fit::<8>(0, 0, act, 1024));
    }
    for ((seed, name), g) in inputs {
        let g = g.map(Option::unwrap);
        let task = Task::new(seed as u64, &[262144], 0.5);
        let act = match name.as_str() {
            "relu" => Activation::Relu,
            "smooth" => Activation::Smooth,
            _ => unreachable!(),
        };
        let now = Instant::now();
        let choice = black_box(task.select::<8>(0, act, LIMIT));
        let forecast = now.elapsed().as_nanos();
        assert_eq!(choice, (0..STARTS).min_by_key(|&i| g[i].0).unwrap());
        let steps = g.map(|t| t.1.min(LIMIT));
        let mut duration = [0u128; STARTS];
        for j in 0..STARTS {
            let i = (seed + j) % STARTS;
            let now = Instant::now();
            black_box(task.fit::<8>(0, i, act, steps[i]));
            duration[i] = now.elapsed().as_nanos();
        }
        let random = duration.iter().sum::<u128>() as f64 / STARTS as f64;
        let updates = steps.iter().sum::<usize>() as f64 / STARTS as f64;
        println!(
            "{seed},{name},{choice},{forecast},{},{random},{},{updates}",
            duration[choice], steps[choice]
        );
    }
}
