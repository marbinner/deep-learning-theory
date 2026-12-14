//! Larger runs of the tetrahedron experiment. See the README for the CSV columns.
use dlt_experiments::neuron_growth::{self as growth, STEP, Unit};

#[cfg(feature = "cuda")]
mod cuda;

fn sweep(seed: u64) {
    let start = growth::gaussian(seed, 200);
    let times: Vec<_> = start.iter().copied().map(growth::growth_time).collect();
    let (matched, common) = growth::match_times(&start, &times);
    let shifted = growth::shift_norms(&matched);
    let first = (0..times.len()).min_by(|&i, &j| times[i].total_cmp(&times[j])).unwrap();
    let predicted = format!("{},{},{}", times[first], first, growth::predicted_direction(start[first]));
    let tied = format!("{common},,");
    let initial = growth::measure(&start, &start).near;
    let emit = |variant: &str, step: &str, scale: f64, limit: f64, units: &[Unit], time: &str, forecast: &str| {
        let m = growth::measure(&start, units);
        println!(
            "{seed},{variant},{step},{scale},{limit},{initial},{},{},{},{},{},{},{},{},{time},{forecast}",
            m.near, m.occupied, m.min_count, m.leader, m.share, m.corner, m.predicted, m.output
        );
    };
    emit("gaussian", "Adam", 0.001, 0.1, &growth::adam_weights(seed), "", ",,");
    for scale in [0.003, 0.001, 0.0003, 0.0001] {
        for limit in [0.1, scale * scale] {
            for (name, units, forecast) in [
                ("gaussian", &start, predicted.as_str()),
                ("matched", &matched, tied.as_str()),
                ("permuted", &shifted, ",,"),
            ] {
                // Repeat the primary scale with half the step size. The extra
                // control at this scale uses just the smaller step.
                for (label, step) in [("step", STEP), ("half", STEP / 2.)] {
                    if (step == STEP && name == "permuted") || (step != STEP && scale != 0.001) {
                        continue;
                    }
                    let (q, t) = growth::flow(units, scale, limit, step);
                    emit(name, label, scale, limit, &q, &t.to_string(), forecast);
                }
            }
        }
    }
}

/// For large widths, screen starts by the gap between the two fastest
/// predicted growth times without integrating the full network.
fn gap(seed: u64, width: usize) {
    let start = growth::gaussian(seed, width);
    #[cfg(feature = "cuda")]
    let times = cuda::times(&start);
    #[cfg(not(feature = "cuda"))]
    let times = start.into_iter().map(growth::growth_time);
    let (mut first, mut second) = (f64::INFINITY, f64::INFINITY);
    for t in times {
        assert!(t.is_finite() && t > 0.);
        if t < first {
            second = first;
            first = t;
        } else if t < second {
            second = t;
        }
    }
    println!("{seed},{width},{first},{second},{}", second - first);
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match &args[..] {
        [cmd, begin, end] if cmd == "sweep" => {
            println!(
                "seed,variant,solver,eps,cutoff,initial_near,near,occupied,minimum_count,top,share,corner,aligned_to_prediction,max_output,scaled_time,predicted_time,predicted_first,predicted_corner"
            );
            for seed in begin.parse::<u64>().unwrap()..=end.parse().unwrap() {
                sweep(seed);
            }
        }
        [cmd, width, begin, end] if cmd == "gaps" => {
            let width = width.parse().unwrap();
            assert!(width >= 2);
            println!("seed,width,first,second,gap");
            for seed in begin.parse::<u64>().unwrap()..=end.parse().unwrap() {
                gap(seed, width);
            }
        }
        _ => {
            eprintln!("Usage: condensation sweep FIRST_SEED LAST_SEED | gaps WIDTH FIRST_SEED LAST_SEED");
            std::process::exit(2);
        }
    }
}
