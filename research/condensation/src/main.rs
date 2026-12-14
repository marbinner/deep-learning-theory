//! Larger runs of the neuron growth experiments. See the README for the CSV columns.
use dlt_experiments::neuron_growth::{self as growth, STEP, Unit};

#[cfg(feature = "cuda")]
mod cuda;
mod threshold;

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

/// Compare the predicted and observed participation of all units without
/// normalizing their growth times. Reuse a draw across scales.
fn width_sweep(width: usize, begin: u64, end: u64) {
    use growth::competition::{effective_count, norms_at};
    assert!(width >= 2 && begin <= end);
    println!("seed,width,scale,first_time,gap,predicted_count,observed_count");
    for seed in begin..=end {
        let units = growth::gaussian(seed, width);
        let mut times: Vec<_> = units.iter().copied().map(growth::growth_time).collect();
        times.sort_unstable_by(f64::total_cmp);
        let first = times[0];
        let gap = times[1] - first;
        for scale in [1e-2, 1e-3, 1e-4, 1e-5] {
            assert!(first > scale, "observation before training for seed {seed}, scale {scale}");
            let weights: Vec<_> = times.iter().map(|t| (1. + (t - first) / scale).powi(-2)).collect();
            let predicted = effective_count(&weights);
            let actual = effective_count(&norms_at(&units, scale, first - scale, STEP));
            println!("{seed},{width},{scale},{first},{gap},{predicted},{actual}");
        }
    }
}

fn pairs(begin: u64, end: u64) {
    use growth::competition::{GAPS, SCALES, observe, prediction};
    assert!(begin <= end);
    println!("seed,scale,gap,step,predicted_ratio,ratio,predicted_count,count,scaled_first_norm");
    for seed in begin..=end {
        for scale in SCALES {
            for gap in GAPS {
                let (ratio, count) = prediction(2, gap);
                for step in [STEP, STEP / 2.] {
                    let obs = observe(seed, 2, scale, gap, step);
                    println!(
                        "{seed},{scale},{gap},{step},{ratio},{},{count},{},{}",
                        obs.ratio, obs.effective, obs.first
                    );
                }
            }
        }
    }
}

/// At fixed mass m ε², separate the first neuron from the rest of the network.
fn transition(width: usize, begin: u64, end: u64) {
    assert!(width >= 2 && begin <= end);
    println!("seed,width,mass,scale,first_time,gap,leader,others,net,others_mean,largest_other,effective");
    for seed in begin..=end {
        for mass in [0.01, 0.04] {
            let scale = (mass / width as f64).sqrt();
            let o = growth::width::observe(seed, width, scale, STEP);
            println!(
                "{seed},{width},{mass},{scale},{},{},{},{},{},{},{},{}",
                o.first, o.gap, o.leader, o.others, o.net, o.others_mean, o.largest_other, o.effective
            );
        }
    }
}

fn crossings(width: usize, begin: u64, end: u64) {
    assert!(width >= 2 && begin <= end);
    let c = 2. / 3f64.sqrt();
    let log_width = (width as f64).ln();
    println!("seed,width,kappa,scale,initial,time_ratio,largest,smallest_output");
    for seed in begin..=end {
        for kappa in [0.25, 1., 2.] {
            let scale = growth::width::crossing_scale(width, kappa);
            let o = growth::width::crossing(seed, width, scale, STEP);
            println!(
                "{seed},{width},{kappa},{scale},{},{},{},{}",
                o.initial,
                c * log_width * o.scaled_time,
                o.largest,
                o.smallest_output
            );
        }
    }
}

fn sequence(width: usize, begin: u64, end: u64) {
    use growth::sequence::{FLOW_STEP, forecast, train};
    assert!(width >= 2 && begin <= end);
    println!(
        "seed,width,scale,step,predicted_first_time,predicted_first_unit,predicted_first_vertex,original_second_time,original_second_unit,original_second_vertex,predicted_second_time,predicted_second_unit,predicted_second_vertex,first_time,first_unit,first_vertex,second_time,second_unit,second_vertex"
    );
    for seed in begin..=end {
        let start = growth::gaussian(seed, width);
        let p = forecast(&start);
        for scale in [0.15, 0.10, 0.03, 0.01, 0.005] {
            for step in [FLOW_STEP, FLOW_STEP / 2.] {
                if step != FLOW_STEP && scale == 0.005 {
                    continue;
                }
                let (first, second) = train(&start, scale, step);
                print!("{seed},{width},{scale},{step}");
                for e in [p.first, p.runner_up, p.second, first, second] {
                    print!(",{},{},{}", e.time, e.neuron, e.vertex);
                }
                println!();
            }
        }
    }
}

fn recursive(width: usize, begin: u64, end: u64, scale: f64, step: f64) {
    use growth::sequence::recursive::{forecast, train};
    assert!(begin <= end);
    println!("seed,width,scale,step,stage,predicted_time,predicted_unit,predicted_vertex,observed_time,observed_unit,observed_vertex");
    for seed in begin..=end {
        let start = growth::gaussian(seed, width);
        let prediction = forecast(&start);
        let observed = train(&start, scale, step);
        for (i, (p, m)) in prediction.into_iter().zip(observed).enumerate() {
            print!("{seed},{width},{scale},{step},{}", i + 1);
            for event in [p, m] {
                if let Some(e) = event {
                    print!(",{},{},{}", e.time, e.neuron, e.vertex);
                } else {
                    print!(",,,");
                }
            }
            println!();
        }
    }
}

fn geometry(case: &str, begin: u64, end: u64, scale: f64, step: f64) {
    use growth::geometry::{Data, Rule};
    let data = Data::new(case);
    assert!(begin <= end);
    println!(
        "case,seed,scale,step,stage,observed_time,observed_unit,observed_vertex,weighted_time,weighted_unit,weighted_vertex,centered_time,centered_unit,centered_vertex,regular_time,regular_unit,regular_vertex,snapshot_0,snapshot_1,snapshot_2,snapshot_3"
    );
    for seed in begin..=end {
        let start = growth::gaussian(seed, 12);
        let forecasts = [Rule::Weighted, Rule::Centered, Rule::Regular].map(|rule| data.forecast(&start, rule));
        let run = data.train(&start, scale, step);
        for (i, observed) in run.events.into_iter().enumerate() {
            print!("{case},{seed},{scale},{step},{}", i + 1);
            for event in [observed, forecasts[0][i], forecasts[1][i], forecasts[2][i]] {
                if let Some(e) = event {
                    print!(",{},{},{}", e.time, e.neuron, e.vertex);
                } else {
                    print!(",,,");
                }
            }
            if let (0, Some(r)) = (i, run.snapshot) {
                for value in r {
                    print!(",{value}");
                }
            } else {
                print!(",,,,");
            }
            println!();
        }
    }
}

fn clouds(case: &str, name: &str, n: usize, begin: u64, end: u64, scale: f64, step: f64) {
    use growth::clouds::{self, Activation, Sample};
    let act = match name {
        "tanh" => Activation::Tanh,
        "cubic" => Activation::Cubic,
        _ => panic!("expected tanh or cubic"),
    };
    assert!(begin <= end);
    println!(
        "case,activation,n,seed,scale,step,observed_first,first_time,observed_second,second_time,forecast_first,first_eta,fit,fit_eta,runner,runner_eta,reset,reset_eta,projection,projection_eta,first_cosine,second_cosine,loss_at_stop,retained,retained_eta,retained_cosine"
    );
    for seed in begin..=end {
        let data = Sample::new(case, n, seed);
        let start = clouds::start(seed);
        let p = data.predict(&start, act, scale, step < 0.5);
        let o = data.train(&start, act, scale, step);
        print!("{case},{name},{n},{seed},{scale},{step}");
        for event in [o.first, o.second, p.first, p.second, p.runner, p.reset, p.projection] {
            if let Some(e) = event {
                print!(",{},{}", e.neuron, e.time)
            } else {
                print!(",,")
            }
        }
        for pair in [p.first.zip(o.first), p.second.zip(o.second)] {
            print!(",");
            if let Some((a, b)) = pair {
                print!("{}", clouds::similarity(a, b, act, seed));
            }
        }
        print!(",{}", o.loss);
        if let Some(e) = p.retained {
            print!(",{},{},", e.neuron, e.time);
            if let Some(b) = o.second {
                print!("{}", clouds::similarity(e, b, act, seed));
            }
            println!();
        } else {
            println!(",,,");
        }
    }
}

fn transfer(case: &str, n: usize, begin: u64, end: u64, scale: f64, step: f64) {
    assert!(begin <= end);
    println!(
        "case,n,seed,scale,step,stage,beta_hat,predicted_unit,forecast,train_proxy,zero,oracle,shadow,observed_unit,time,population,test,train_actual,checkpoint,lower,upper,sine,cosine,planar,planar_checkpoint,planar_lower,planar_upper"
    );
    for seed in begin..=end {
        for (i, row) in growth::clouds::transfer::run_pair(case, n, seed, scale, step)
            .into_iter()
            .enumerate()
        {
            print!("{case},{n},{seed},{scale},{step},{},{}", i + 1, row.beta);
            if let Some(p) = row.predicted {
                print!(",{},{},{},{},{}", p.neuron, p.estimate, p.training, p.zero, p.oracle)
            } else {
                print!(",,,,,")
            }
            if let Some(shadow) = row.shadow {
                print!(",{shadow}")
            } else {
                print!(",")
            }
            if let Some(m) = row.measured {
                print!(
                    ",{},{},{},{},{},{},{},{}",
                    m.neuron, m.time, m.exact, m.test, m.training, m.estimated, m.bounds[0], m.bounds[1]
                );
            } else {
                print!(",,,,,,,,")
            }
            print!(",{},{},", row.moments[0], row.moments[1]);
            if let Some(p) = row.predicted {
                print!("{}", p.planar);
            }
            if let Some(m) = row.measured {
                println!(",{},{},{}", m.planar, m.planar_bounds[0], m.planar_bounds[1]);
            } else {
                println!(",,,");
            }
        }
    }
}

fn selection(case: &str, n: usize, begin: u64, end: u64, step: f64) {
    assert!(begin <= end);
    println!(
        "case,n,seed,step,predicted,training,loo,fixed_index,half,switches,absent,proxy_population,deleted_population,observed,population,train_actual,first_split,repeated,half_population,split_variance"
    );
    for seed in begin..=end {
        let r = growth::clouds::transfer::selection::evaluate(case, n, seed, step);
        let index = r.predicted.map(|j| j.to_string()).unwrap_or_default();
        print!(
            "{case},{n},{seed},{step},{index},{},{},{},{},{},{},{},{}",
            r.training, r.leave_one_out, r.fixed_index, r.halves, r.switches, r.absent, r.population, r.deleted_population
        );
        match r.observed {
            Some((j, p, t)) => print!(",{j},{p},{t}"),
            None => print!(",,,"),
        }
        println!(",{},{},{},{}", r.first_split, r.repeated, r.half_population, r.split_variance);
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match &args[..] {
        [cmd, begin, end] if cmd == "rotated" || cmd == "bias" => {
            threshold::dense::run(begin.parse().unwrap(), end.parse().unwrap(), cmd == "bias")
        }
        [cmd, d, begin, end] if cmd == "threshold" => threshold::sweep(d.parse().unwrap(), begin.parse().unwrap(), end.parse().unwrap()),
        [cmd, case, n, begin, end, step] if cmd == "selection" => selection(
            case,
            n.parse().unwrap(),
            begin.parse().unwrap(),
            end.parse().unwrap(),
            step.parse().unwrap(),
        ),
        [cmd, case, n, begin, end, scale, step] if cmd == "transfer" => transfer(
            case,
            n.parse().unwrap(),
            begin.parse().unwrap(),
            end.parse().unwrap(),
            scale.parse().unwrap(),
            step.parse().unwrap(),
        ),
        [cmd, case, name, n, begin, end, scale, step] if cmd == "clouds" => clouds(
            case,
            name,
            n.parse().unwrap(),
            begin.parse().unwrap(),
            end.parse().unwrap(),
            scale.parse().unwrap(),
            step.parse().unwrap(),
        ),
        [cmd, case, begin, end, scale, step] if cmd == "geometry" => geometry(
            case,
            begin.parse().unwrap(),
            end.parse().unwrap(),
            scale.parse().unwrap(),
            step.parse().unwrap(),
        ),
        [cmd, width, begin, end, scale, step] if cmd == "recursive" => recursive(
            width.parse().unwrap(),
            begin.parse().unwrap(),
            end.parse().unwrap(),
            scale.parse().unwrap(),
            step.parse().unwrap(),
        ),
        [cmd, width, seed, scale, step] if cmd == "trajectory" => {
            let start = growth::gaussian(seed.parse().unwrap(), width.parse().unwrap());
            println!("scaled_time,loss");
            growth::sequence::recursive::trajectory(&start, scale.parse().unwrap(), step.parse().unwrap(), |t, l| println!("{t},{l}"));
        }
        [cmd, width, begin, end] if cmd == "crossings" => crossings(width.parse().unwrap(), begin.parse().unwrap(), end.parse().unwrap()),
        [cmd, width, begin, end] if cmd == "transition" => transition(width.parse().unwrap(), begin.parse().unwrap(), end.parse().unwrap()),
        [cmd, width, seed, scale] if cmd == "trace" => {
            let start = growth::gaussian(seed.parse().unwrap(), width.parse().unwrap());
            println!("scaled_time,loss");
            growth::sequence::train_with_trace(&start, scale.parse().unwrap(), growth::sequence::FLOW_STEP, |time, loss| {
                println!("{time},{loss}")
            });
        }
        [cmd, width, begin, end] if cmd == "sequence" => sequence(width.parse().unwrap(), begin.parse().unwrap(), end.parse().unwrap()),
        [cmd, begin, end] if cmd == "pairs" => pairs(begin.parse().unwrap(), end.parse().unwrap()),
        [cmd, width, begin, end] if cmd == "widths" => width_sweep(width.parse().unwrap(), begin.parse().unwrap(), end.parse().unwrap()),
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
            eprintln!(
                "Usage: condensation (rotated|bias) FIRST_SEED LAST_SEED | threshold D FIRST_SEED LAST_SEED | selection DATA N FIRST_SEED LAST_SEED STEP | transfer DATA N FIRST_SEED LAST_SEED SCALE STEP | (sweep|pairs) FIRST_SEED LAST_SEED | (gaps|widths|transition|crossings|sequence) WIDTH FIRST_SEED LAST_SEED | trace WIDTH SEED SCALE | recursive WIDTH FIRST_SEED LAST_SEED SCALE STEP | trajectory WIDTH SEED SCALE STEP | geometry CASE FIRST_SEED LAST_SEED SCALE STEP | clouds DATA ACTIVATION N FIRST_SEED LAST_SEED SCALE STEP"
            );
            std::process::exit(2);
        }
    }
}
