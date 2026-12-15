//! Score the comparison fixed in Test 5 on the complete confirmation CSV.
use dlt_figures::rng::Rng;
use std::{
    collections::BTreeMap,
    io::{self, BufRead},
};

const LIMIT: usize = 4096;
const N: usize = 256;
const STARTS: usize = 4;

#[derive(Clone, Copy, Debug)]
struct Run {
    forecast: usize,
    quadratic: usize,
    training: usize,
    oracle: usize,
    norm: f64,
    small: usize,
    tenth: usize,
    recovery: f64,
    first_change: usize,
    changed: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule {
    Positive,
    Quadratic,
    Training,
    Oracle,
    Norm,
    BestSmall,
    BestTenth,
    Random,
}

fn choose(runs: &[Run; STARTS], rule: Rule) -> Run {
    if rule == Rule::Norm {
        return *runs.iter().min_by(|l, r| r.norm.total_cmp(&l.norm)).unwrap();
    }
    *runs
        .iter()
        .min_by_key(|r| match rule {
            Rule::Positive => r.forecast,
            Rule::Quadratic => r.quadratic,
            Rule::Training => r.training,
            Rule::Oracle => r.oracle,
            Rule::BestSmall => r.small,
            Rule::BestTenth => r.tenth,
            _ => unreachable!(),
        })
        .unwrap()
}

#[derive(Default)]
struct Stats {
    n: usize,
    times: [usize; 2],
    misses: [usize; 2],
    fastest: [usize; 2],
    within: usize,
    changed: f64,
    first: usize,
    recovery: f64,
}
impl Stats {
    fn add(&mut self, r: Run, best: [usize; 2]) {
        self.n += 1;
        for (i, t) in [r.small, r.tenth].into_iter().enumerate() {
            self.times[i] += t;
            self.misses[i] += usize::from(t > LIMIT);
            self.fastest[i] += usize::from(t <= LIMIT && t == best[i]);
        }
        self.within +=
            usize::from(r.small <= LIMIT && r.forecast <= LIMIT && 4 * r.small <= 5 * r.forecast && 4 * r.forecast <= 5 * r.small);
        self.first += usize::from(r.first_change < r.small);
        self.changed += r.changed;
        self.recovery += r.recovery;
    }
}

fn interval(pairs: &[(usize, usize)]) -> (f64, f64) {
    let mut rng = Rng::new(710001);
    let mut draws = Vec::with_capacity(10000);
    for _ in 0..10000 {
        let (mut selected, mut sum) = (0, 0);
        for _ in pairs {
            let (a, b) = pairs[(rng.uniform() * pairs.len() as f64) as usize];
            selected += a;
            sum += b;
        }
        draws.push((selected * STARTS) as f64 / sum as f64);
    }
    draws.sort_by(f64::total_cmp);
    (draws[249], draws[9749])
}

type Cell = (String, usize, usize, String);
type Group = BTreeMap<usize, [Option<Run>; STARTS]>;

fn report(cell: Cell, rows: Group) {
    let (beta, n, width, act) = cell;
    assert_eq!(rows.len(), N);
    let groups: Vec<_> = rows.into_values().map(|g| g.map(Option::unwrap)).collect();
    for rule in [
        Rule::Random,
        Rule::Positive,
        Rule::Quadratic,
        Rule::Training,
        Rule::Norm,
        Rule::Oracle,
        Rule::BestSmall,
        Rule::BestTenth,
    ] {
        let mut stats = Stats::default();
        let mut pairs = Vec::new();
        let mut total = 0;
        for group in &groups {
            let best = [choose(group, Rule::BestSmall).small, choose(group, Rule::BestTenth).tenth];
            let sum = group.iter().map(|r| r.tenth).sum::<usize>();
            total += sum;
            if rule == Rule::Random {
                for &r in group {
                    stats.add(r, best);
                }
            } else {
                let r = choose(group, rule);
                stats.add(r, best);
                pairs.push((r.tenth, sum));
            }
        }
        let count = stats.n as f64;
        let mean = stats.times[1] as f64 / count;
        let ratio = mean / (total as f64 / (N * STARTS) as f64);
        let ci = if rule == Rule::Positive {
            let (lo, hi) = interval(&pairs);
            format!("{lo},{hi}")
        } else {
            String::from(",")
        };
        println!(
            "{beta},{n},{width},{act},{rule:?},{},{},{mean},{},{},{},{},{},{},{},{},{},{ratio},{ci}",
            stats.n,
            stats.times[0] as f64 / count,
            stats.misses[0],
            stats.misses[1],
            stats.fastest[0],
            stats.fastest[1],
            stats.within,
            stats.first,
            stats.changed / count,
            stats.recovery / count,
            total
        );
    }
}

fn main() {
    let mut cells = BTreeMap::<Cell, Group>::new();
    for line in io::stdin().lock().lines().skip(1) {
        let line = line.unwrap();
        let f: Vec<_> = line.split(',').collect();
        assert_eq!(f.len(), 19);
        let number = |i: usize| f[i].parse::<usize>().unwrap();
        let real = |i: usize| f[i].parse::<f64>().unwrap();
        let (seed, n, width, start) = (number(0), number(2), number(3), number(5));
        assert!((240101..=240356).contains(&seed));
        assert!(matches!(width, 8 | 32) && matches!(f[4], "relu" | "smooth"));
        assert!(matches!(f[1], "0.25" | "0.5" | "0.75"));
        assert!(matches!(n, 262144 | 4194304) || (f[1] == "0.5" && matches!(n, 1024 | 16384)));
        assert_eq!(number(6), LIMIT);
        for col in [10, 11, 12, 13, 14, 15, 17] {
            assert!((1..=LIMIT + 1).contains(&number(col)));
        }
        for col in [7, 8, 9, 16, 18] {
            assert!(real(col).is_finite());
        }
        let value = Run {
            norm: real(8),
            quadratic: number(10),
            forecast: number(11),
            training: number(12),
            oracle: number(13),
            small: number(14),
            tenth: number(15),
            recovery: real(16),
            first_change: number(17),
            changed: real(18),
        };
        let key = (f[1].to_owned(), n, width, f[4].to_owned());
        let group = cells.entry(key).or_default().entry(seed).or_default();
        assert!(group[start].replace(value).is_none());
    }
    assert_eq!(cells.len(), 32);
    assert!(
        cells
            .values()
            .all(|g| g.len() == N && g.values().all(|v| v.iter().all(Option::is_some)))
    );
    println!(
        "beta,n,width,activation,rule,rows,mean_small,mean_tenth,miss_small,miss_tenth,fastest_small,fastest_tenth,positive_within_1.25,sign_change_before_capped_small,mean_changed_fraction,mean_final_recovery,all_tenth_sum,ratio_to_random,lower,upper"
    );
    for (cell, rows) in cells {
        report(cell, rows);
    }
}
