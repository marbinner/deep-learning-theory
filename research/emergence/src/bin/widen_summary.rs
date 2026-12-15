//! Pair all schedules and interventions before taking any averages. The only
//! independent resampling unit in Test 6 is a task seed, including when pooled.
use dlt_experiments::onset::rotated::width::{CHECKPOINTS, HORIZON};
use dlt_figures::rng::Rng;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufRead, BufReader},
};

const TASKS: usize = 256;
const FIRST: u64 = 600101;
const REPS: usize = 10_000;
const STEPS: usize = CHECKPOINTS.len();
const FINAL: usize = STEPS - 1;
const PLANS: [&str; 4] = ["Narrow", "Wide", "Common", "Matched"];
const LABELS: [&str; 4] = ["A", "B", "Mean", "Switch"];
const NARROW: usize = 0;
const WIDE: usize = 1;
const COMMON: usize = 2;
const MATCHED: usize = 3;
const A: usize = 0;
const B: usize = 1;
const MEAN: usize = 2;
const SWITCH: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Setting {
    eighths: u8,
    n: usize,
    activation: &'static str,
}
impl Setting {
    fn primary(self) -> bool {
        self.eighths == 4
    }
    fn name(self) -> String {
        format!("{},{},{}", self.eighths as f64 / 8., self.n, self.activation)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Score {
    first: usize,
    gain: f64,
    signal: f64,
    orthogonal: f64,
    step: f64,
    hidden: f64,
    variance: f64,
    perpendicular: f64,
    alignment: f64,
}
struct Case {
    t8: usize,
    t32: usize,
    delay: f64,
    difference: f64,
    scores: [[[Score; STEPS]; 4]; 4],
}

fn key(v: &[&str]) -> (Setting, u64) {
    let seed = v[0].parse().unwrap();
    let eighths = match v[1] {
        "0.5" => 4,
        "0.375" => 3,
        "0.625" => 5,
        _ => panic!("unknown beta"),
    };
    let n = v[2].parse().unwrap();
    let activation = match v[3] {
        "relu" => "relu",
        "smooth" => "smooth",
        _ => panic!("unknown activation"),
    };
    assert!((FIRST..FIRST + TASKS as u64).contains(&seed));
    assert!(if eighths == 4 {
        matches!(n, 1024 | 2048 | 4096 | 8192 | 16384 | 65536)
    } else {
        matches!(n, 2048 | 8192)
    });
    (Setting { eighths, n, activation }, seed)
}
fn number(s: &str) -> f64 {
    let x = s.parse::<f64>().unwrap();
    assert!(x.is_finite(), "nonfinite value {s}");
    x
}
fn read(path: &str, header: &str, mut visit: impl FnMut(&[&str])) {
    let mut lines = BufReader::new(File::open(path).unwrap()).lines();
    assert_eq!(lines.next().unwrap().unwrap(), header);
    let columns = header.split(',').count();
    for line in lines {
        let line = line.unwrap();
        let v: Vec<_> = line.split(',').collect();
        assert_eq!(v.len(), columns);
        visit(&v)
    }
}
type Panel = BTreeMap<Setting, Vec<Case>>;

fn load(forecasts: &str, scores: &str) -> Panel {
    let mut cases = BTreeMap::new();
    read(forecasts, "seed,beta,n,activation,t8,t32,delay,penalty,difference", |v| {
        let (s, id) = key(v);
        let t8 = v[4].parse().unwrap();
        let t32 = v[5].parse().unwrap();
        let delay = number(v[6]);
        let penalty = number(v[7]);
        let difference = number(v[8]);
        assert!([t8, t32].iter().all(|&i| (1..=HORIZON + 1).contains(&i)));
        let beta = s.eighths as f64 / 8.;
        assert_eq!(penalty, 80. * (1. - beta * beta) / (s.n as f64 * beta * beta));
        assert_eq!(difference, delay - penalty);
        let case = Case {
            t8,
            t32,
            delay,
            difference,
            scores: Default::default(),
        };
        assert!(cases.insert((s, id), case).is_none());
    });
    assert_eq!(cases.len(), 20 * TASKS);
    read(
        scores,
        "seed,beta,n,activation,schedule,labels,steps,readout_step,hidden_step,tenth,gain,signal,orthogonal,variance_signal,variance_orthogonal,alignment",
        |v| {
            let k = key(v);
            let case = cases.get_mut(&k).unwrap();
            let s = PLANS.iter().position(|&x| x == v[4]).unwrap();
            let l = LABELS.iter().position(|&x| x == v[5]).unwrap();
            assert!(s != COMMON || l == A);
            let steps = v[6].parse().unwrap();
            let i = CHECKPOINTS.iter().position(|&x| x == steps).unwrap();
            let a = &mut case.scores[s][l][i];
            assert_eq!(a.first, 0, "duplicate observation");
            a.first = v[9].parse().unwrap();
            a.gain = number(v[10]);
            a.signal = number(v[11]);
            a.orthogonal = number(v[12]);
            a.step = number(v[7]);
            a.hidden = number(v[8]);
            assert!(a.step > 0.);
            assert_eq!(a.hidden, if s == MATCHED { 4. * a.step } else { a.step });
            assert!(a.orthogonal >= -1e-12 && (a.gain - 1. + (1. - a.signal).powi(2) + a.orthogonal).abs() < 1e-10);
            assert!(a.gain < 0.1 || a.first <= steps);
            if l == A && s != COMMON {
                a.variance = number(v[13]);
                a.perpendicular = number(v[14]);
                a.alignment = number(v[15]);
                assert!(a.variance >= 0. && a.perpendicular >= -1e-12);
            } else {
                assert!(v[13..].iter().all(|x| x.is_empty()));
            }
        },
    );
    let mut panel = Panel::new();
    for ((settings, id), case) in cases {
        let list = panel.entry(settings).or_default();
        assert_eq!(id, FIRST + list.len() as u64);
        for (s, arms) in case.scores.iter().enumerate() {
            for (l, path) in arms.iter().enumerate() {
                if s == COMMON && l != A {
                    continue;
                }
                for (i, row) in path.iter().enumerate() {
                    assert!((1..=CHECKPOINTS[i] + 1).contains(&row.first));
                    assert_eq!(row.first, path[FINAL].first.min(CHECKPOINTS[i] + 1));
                    assert_eq!(row.step, arms[A][0].step);
                    if s != WIDE {
                        assert_eq!(row.step, case.scores[NARROW][A][0].step);
                    }
                    if l == SWITCH && CHECKPOINTS[i] <= 1024 {
                        let start = arms[A][i];
                        assert_eq!(
                            (row.first, row.gain, row.signal, row.orthogonal),
                            (start.first, start.gain, start.signal, start.orthogonal)
                        );
                    }
                    if l == A && s != COMMON {
                        let expected = (row.signal - arms[B][i].signal).powi(2) / 2.;
                        assert!((row.variance - expected).abs() < 1e-11);
                    }
                }
            }
        }
        list.push(case);
    }
    assert_eq!(panel.len(), 20);
    panel
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}
fn indicator(v: bool) -> f64 {
    u8::from(v) as f64
}
impl Case {
    fn last(&self, s: usize, l: usize) -> Score {
        self.scores[s][l][FINAL]
    }
    fn delta(&self, l: usize) -> f64 {
        self.last(WIDE, l).gain - self.last(NARROW, l).gain
    }
    fn gap(&self) -> f64 {
        self.delta(A)
    }
    fn signal_reduction(&self) -> f64 {
        (1. - self.last(NARROW, A).signal).powi(2) - (1. - self.last(WIDE, A).signal).powi(2)
    }
    fn late_gain(&self) -> f64 {
        self.gap() * indicator(self.last(NARROW, A).first > 2048)
    }
    fn chosen(&self, wide: bool) -> f64 {
        self.last(usize::from(wide), A).gain
    }
}

struct Resamples(Vec<usize>);
impl Resamples {
    fn new() -> Self {
        let mut rng = Rng::new(720001);
        Self((0..TASKS * REPS).map(|_| (rng.uniform() * TASKS as f64) as usize).collect())
    }

    fn ratio(&self, label: &str, numerator: &[f64], denominator: Option<&[f64]>) -> f64 {
        assert_eq!(numerator.len(), TASKS);
        let value = mean(numerator) / denominator.map_or(1., mean);
        let mut stats: Vec<_> = self
            .0
            .chunks_exact(TASKS)
            .map(|ids| {
                let total = |v: &[f64]| ids.iter().map(|&j| v[j]).sum::<f64>();
                total(numerator) / denominator.map_or(TASKS as f64, total)
            })
            .collect();
        assert!(stats.iter().all(|x| x.is_finite()));
        stats.sort_unstable_by(f64::total_cmp);
        println!("{label},{value},{},{},", stats[249], stats[9749]);
        value
    }
    fn estimate(&self, label: &str, values: &[f64]) -> f64 {
        self.ratio(label, values, None)
    }
}
fn plain(label: &str, value: f64) {
    println!("{label},{value},,,");
}
fn condition(label: &str, score: f64, pass: bool) {
    println!("{label},{score},,,{}", if pass { "pass" } else { "fail" });
}

fn describe(setting: Setting, cases: &[Case]) {
    // One row per mean or quantile, on the complete predeclared panel.
    for (s, plan) in PLANS.iter().enumerate() {
        for (l, name) in LABELS.iter().enumerate() {
            if s == COMMON && l != A {
                continue;
            }
            for (i, steps) in CHECKPOINTS.iter().enumerate() {
                let prefix = format!("arms,{},{plan},{name},{steps}", setting.name());
                let mut signals = Vec::new();
                let mut sums = [0.; 10];
                for case in cases {
                    let v = case.scores[s][l][i];
                    let values = [
                        v.gain,
                        v.signal,
                        (v.signal - 1.).powi(2),
                        v.orthogonal,
                        v.first as f64,
                        indicator(v.first > *steps),
                        indicator(v.gain < 0.9),
                        v.variance,
                        v.perpendicular,
                        v.alignment,
                    ];
                    for (a, b) in sums.iter_mut().zip(values) {
                        *a += b;
                    }
                    signals.push(v.signal);
                }
                for (j, key) in [
                    "gain",
                    "signal",
                    "signal_error",
                    "orthogonal",
                    "tenth",
                    "miss",
                    "below90",
                    "var_signal",
                    "var_orthogonal",
                    "alignment",
                ]
                .iter()
                .enumerate()
                {
                    if j >= 7 && (s == COMMON || l != A) {
                        continue;
                    }
                    plain(&format!("{prefix},{key}"), sums[j] / TASKS as f64);
                }
                signals.sort_unstable_by(f64::total_cmp);
                for (key, index) in [("signal_p10", 25), ("signal_median", 127), ("signal_p90", 230)] {
                    plain(&format!("{prefix},{key}"), signals[index]);
                }
            }
        }
    }
}

fn outcomes(s: Setting, cases: &[Case], draws: &Resamples) {
    let prefix = format!("effect,{},wide-minus-narrow,A,{HORIZON}", s.name());
    let read = |f: fn(&Case) -> f64| cases.iter().map(f).collect::<Vec<_>>();
    let estimate = |name: &str, f: fn(&Case) -> f64| draws.estimate(&format!("{prefix},{name}"), &read(f));
    let gap = estimate("gain", Case::gap);
    let lost = estimate("wider_loses", |x| indicator(x.gap() < 0.));
    let signal = estimate("signal_error_reduction", Case::signal_reduction);
    let late = estimate("late_contribution", Case::late_gain);
    estimate("late_fraction", |x| indicator(x.last(NARROW, A).first > 2048));
    estimate("orthogonal_excess", |x| x.last(WIDE, A).orthogonal - x.last(NARROW, A).orthogonal);
    estimate("miss", |x| {
        indicator(x.last(WIDE, A).first > HORIZON) - indicator(x.last(NARROW, A).first > HORIZON)
    });
    estimate("below90", |x| {
        indicator(x.last(WIDE, A).gain < 0.9) - indicator(x.last(NARROW, A).gain < 0.9)
    });
    estimate("equal_unit_updates", |x| x.scores[WIDE][A][2].gain - x.last(NARROW, A).gain);
    estimate("matched_equal_unit_updates", |x| {
        x.scores[MATCHED][A][2].gain - x.last(NARROW, A).gain
    });
    let perp = estimate("var_orthogonal_excess", |x| {
        x.last(WIDE, A).perpendicular - x.last(NARROW, A).perpendicular
    });
    let align = estimate("alignment_increase", |x| x.last(WIDE, A).alignment - x.last(NARROW, A).alignment);
    let both = estimate("both_labels_gain", |x| (x.gap() + x.delta(B)) * 0.5);
    estimate("mean_labels_gain", |x| x.delta(MEAN));
    let switched = estimate("switch_gain", |x| x.delta(SWITCH));
    estimate("switch_improvement", |x| x.delta(SWITCH) - x.gap());
    let matched = estimate("matched_gain", |x| x.last(MATCHED, A).gain - x.last(NARROW, A).gain);
    estimate("common_gain", |x| x.last(COMMON, A).gain - x.last(NARROW, A).gain);
    let common_save = estimate("common_time_saving", |x| {
        x.last(NARROW, A).first as f64 - x.last(COMMON, A).first as f64
    });
    let matched_save = estimate("matched_time_saving", |x| {
        x.last(NARROW, A).first as f64 - x.last(MATCHED, A).first as f64
    });
    let ratio = draws.ratio(
        &format!("{prefix},tenth_ratio"),
        &read(|x| x.last(WIDE, A).first as f64),
        Some(&read(|x| x.last(NARROW, A).first as f64)),
    );
    let test =
        |name: &str, stat: f64, passed: bool| condition(&format!("tests,{},wide-minus-narrow,A,{HORIZON},{name}", s.name()), stat, passed);
    if s.primary() {
        match s.n {
            1024 => {
                test("faster_low", ratio, ratio < 1.);
                test("lose_low", gap, gap <= -0.10);
                test("variance_explains_half", perp + both / 2., both < 0. && perp >= -both / 2.);
                test("more_alignment", align, align > 0.);
                test("switch_removes_half", switched - gap / 2., gap < 0. && switched >= gap / 2.);
                test("matched_still_loses", matched, matched < 0.);
            }
            16384 => {
                test("positive_mean", gap, gap > 0.);
                test("majority_loses", lost, lost > 0.5);
            }
            65536 => {
                test("higher_gain", gap, gap >= 0.03);
                test("faster_high", ratio, ratio <= 0.80);
                test("signal_explains_half", signal - gap / 2., gap > 0. && signal >= gap / 2.);
                test("late_explains_half", late - gap / 2., gap > 0. && late >= gap / 2.);
                test("common_faster", common_save, common_save > 0.);
                test(
                    "matched_keeps_half",
                    matched_save - common_save / 2.,
                    common_save > 0. && matched_save >= common_save / 2.,
                );
            }
            _ => {}
        }
    }
}

fn decisions(s: Setting, c: &Case) -> [f64; 10] {
    let pick = c.difference > 0.;
    let choice = c.chosen(pick);
    let best = c.chosen(c.gap() > 0.);
    [
        choice,
        indicator(pick),
        indicator(best == choice),
        best - choice,
        choice - c.chosen(false),
        choice - c.chosen(true),
        choice - c.chosen(c.t32 < c.t8),
        choice - c.chosen(s.n > 4096),
        choice - c.chosen(c.delay > 0.),
        best,
    ]
}
const CRITERIA: [&str; 10] = [
    "selected_gain",
    "choose_wide",
    "best_choice",
    "regret",
    "vs_narrow",
    "vs_wide",
    "vs_earlier",
    "vs_size",
    "vs_delay",
    "oracle_gain",
];

fn sign(v: f64) -> i32 {
    i32::from(v > 0.) - i32::from(v < 0.)
}

fn predictions(panel: &Panel, primary: bool, draws: &Resamples) {
    let study = if primary { "primary" } else { "transfer" };
    let mut cells = 0;
    let mut right = 0;
    let mut errors = [0.; 3];
    let mut per_task = [[0.; TASKS]; CRITERIA.len()];
    for (&s, cases) in panel.iter().filter(|(s, _)| s.primary() == primary) {
        cells += 1;
        let m = |f: fn(&Case) -> f64| cases.iter().map(f).sum::<f64>() / TASKS as f64;
        let (truth, forecast, delay) = (m(Case::gap), m(|c| c.difference), m(|c| c.delay));
        let correct = sign(truth) == sign(forecast);
        right += usize::from(correct);
        let discrepancies = [(truth - forecast).abs(), truth.abs(), (truth - delay).abs()];
        for (a, b) in errors.iter_mut().zip(discrepancies) {
            *a += b;
        }
        let cell = format!("forecast,{},decision,A,{HORIZON}", s.name());
        for (name, val) in [
            ("observed", truth),
            ("predicted", forecast),
            ("delay", delay),
            ("absolute_error", discrepancies[0]),
            ("correct_sign", indicator(correct)),
        ] {
            plain(&format!("{cell},{name}"), val);
        }
        let mut measures = [0.; CRITERIA.len()];
        for (i, c) in cases.iter().enumerate() {
            for (j, v) in decisions(s, c).iter().enumerate() {
                per_task[j][i] += v;
                measures[j] += v;
            }
        }
        for (name, v) in CRITERIA.iter().zip(measures) {
            plain(&format!("{cell},{name}"), v / TASKS as f64);
        }
    }
    let prefix = format!("pooled,{study},all,both,decision,A,{HORIZON}");
    condition(
        &format!("{prefix},correct_sign"),
        right as f64 / cells as f64,
        4 * right >= 3 * cells,
    );
    for (name, total) in ["mean_absolute_error", "predict_zero_error", "delay_only_error"].iter().zip(errors) {
        let v = total / cells as f64;
        let label = format!("{prefix},{name}");
        if *name == "mean_absolute_error" {
            condition(&label, v, v <= 0.05);
        } else {
            plain(&label, v);
        }
    }
    for (name, values) in CRITERIA.iter().zip(per_task) {
        let v = draws.estimate(&format!("{prefix},{name}"), &values.map(|x| x / cells as f64));
        if primary && matches!(*name, "vs_narrow" | "vs_wide" | "vs_size" | "vs_earlier") {
            condition(&format!("tests,primary,all,both,decision,A,{HORIZON},{name}"), v, v > 0.);
        }
    }
}
fn verify_clones(file: &str) {
    let mut seen = std::collections::BTreeSet::new();
    let mut maxima = [0f64; 2];
    read(file, "seed,beta,n,activation,through_32,through_4096", |v| {
        let k = key(v);
        assert!(k.0.primary() && matches!(k.0.n, 1024 | 65536) && k.1 < FIRST + 8);
        assert!(seen.insert(k));
        let (x, y) = (number(v[4]), number(v[5]));
        assert!(x >= 0. && y >= x);
        maxima[0] = maxima[0].max(x);
        maxima[1] = maxima[1].max(y);
    });
    assert_eq!(seen.len(), 32);
    condition(
        "control,0.5,endpoints,both,clones,A,32,largest_error",
        maxima[0],
        maxima[0] <= 1e-10,
    );
    plain("control,0.5,endpoints,both,clones,A,4096,largest_error", maxima[1]);
}

fn main() {
    let paths = std::env::args().skip(1).collect::<Vec<_>>();
    assert_eq!(paths.len(), 3, "supply forecast, score and clone CSV paths");
    let panel = load(&paths[0], &paths[1]);
    let draws = Resamples::new();
    println!("section,beta,n,activation,schedule,labels,steps,quantity,value,lower,upper,decision");
    verify_clones(&paths[2]);
    for (&s, cases) in &panel {
        describe(s, cases);
        outcomes(s, cases, &draws);
    }
    predictions(&panel, true, &draws);
    predictions(&panel, false, &draws);
}
