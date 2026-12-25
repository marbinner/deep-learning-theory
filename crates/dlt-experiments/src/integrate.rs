//! Solving ordinary differential equations for the experiments that measure a waiting time.

/// The time and the state at which `stop` first says so, or none before `end`. The method is
/// that of Dormand and Prince of order five, with steps chosen for the relative error `accuracy`.
pub fn until(
    field: impl Fn(&[f64], &mut [f64]),
    mut state: Vec<f64>,
    end: f64,
    accuracy: f64,
    stop: impl Fn(&[f64]) -> bool,
) -> Option<(f64, Vec<f64>)> {
    const STAGES: [&[f64]; 6] = [
        &[1.0 / 5.0],
        &[3.0 / 40.0, 9.0 / 40.0],
        &[44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0],
        &[19372.0 / 6561.0, -25360.0 / 2187.0, 64448.0 / 6561.0, -212.0 / 729.0],
        &[9017.0 / 3168.0, -355.0 / 33.0, 46732.0 / 5247.0, 49.0 / 176.0, -5103.0 / 18656.0],
        &[35.0 / 384.0, 0.0, 500.0 / 1113.0, 125.0 / 192.0, -2187.0 / 6784.0, 11.0 / 84.0],
    ];
    const ERROR: [f64; 7] = [
        71.0 / 57600.0,
        0.0,
        -71.0 / 16695.0,
        71.0 / 1920.0,
        -17253.0 / 339200.0,
        22.0 / 525.0,
        -1.0 / 40.0,
    ];
    let size = state.len();
    let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let mut slopes = vec![vec![0.0; size]; 7];
    field(&state, &mut slopes[0]);
    let mut step = 1e-3 * norm(&state) / norm(&slopes[0]).max(f64::MIN_POSITIVE);
    let mut time = 0.0;
    let mut next = vec![0.0; size];
    // The time of the stop is found by halving the step that crosses it.
    let mut crossing = false;
    while time < end {
        for (stage, weights) in STAGES.iter().enumerate() {
            for i in 0..size {
                next[i] = state[i] + step * weights.iter().zip(&slopes).map(|(w, slope)| w * slope[i]).sum::<f64>();
            }
            field(&next, &mut slopes[stage + 1]);
        }
        let error = (0..size)
            .map(|i| (step * ERROR.iter().zip(&slopes).map(|(w, slope)| w * slope[i]).sum::<f64>()).powi(2))
            .sum::<f64>()
            .sqrt()
            / (accuracy * norm(&state).max(norm(&next)));
        if error > 1.0 || error.is_nan() {
            step *= if error.is_nan() { 0.1 } else { (0.9 * error.powf(-0.2)).max(0.2) };
            continue;
        }
        if stop(&next) {
            crossing = true;
            if step <= 1e-6 * time {
                return Some((time + step, next));
            }
            step *= 0.5;
            continue;
        }
        time += step;
        std::mem::swap(&mut state, &mut next);
        slopes.swap(0, 6);
        if !crossing {
            step *= (0.9 * error.max(1e-10).powf(-0.2)).min(5.0);
        }
    }
    None
}

/// The first time at which `stop` says so, for two equations with rates of very different
/// sizes. `field` gives the right side and its derivatives in the two variables, by rows. The
/// method is that of Rosenbrock with two stages, which damps the fast part, with steps chosen
/// for the error `accuracy`.
pub fn stiff_until(
    field: impl Fn(f64, [f64; 2]) -> ([f64; 2], [[f64; 2]; 2]),
    mut state: [f64; 2],
    accuracy: f64,
    stop: impl Fn([f64; 2]) -> bool,
) -> f64 {
    let share = 1.0 - 0.5f64.sqrt();
    let (mut time, mut step, mut crossing) = (0.0, 1e-3, false);
    loop {
        let (slope, slopes) = field(time, state);
        let entry = |i: usize, j: usize| f64::from(i == j) - share * step * slopes[i][j];
        let determinant = entry(0, 0) * entry(1, 1) - entry(0, 1) * entry(1, 0);
        let solve = |right: [f64; 2]| {
            [
                (right[0] * entry(1, 1) - right[1] * entry(0, 1)) / determinant,
                (right[1] * entry(0, 0) - right[0] * entry(1, 0)) / determinant,
            ]
        };
        let first = solve(slope);
        let (moved, _) = field(time + step, [0, 1].map(|i| state[i] + step * first[i]));
        let second = solve([0, 1].map(|i| moved[i] - 2.0 * first[i]));
        let next = [0, 1].map(|i| state[i] + step * (1.5 * first[i] + 0.5 * second[i]));
        let error = (0..2).map(|i| (0.5 * step * (first[i] + second[i])).abs()).fold(0.0, f64::max) / accuracy;
        if error > 1.0 || error.is_nan() {
            step *= if error.is_nan() { 0.1 } else { (0.9 / error.sqrt()).max(0.2) };
            continue;
        }
        if stop(next) {
            crossing = true;
            if step <= 1e-6 * time {
                return time + step;
            }
            step *= 0.5;
            continue;
        }
        time += step;
        state = next;
        if !crossing {
            step *= (0.9 / error.max(1e-10).sqrt()).min(4.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_to_double_is_that_of_the_exponential() {
        let (time, _) = until(|x, out| out[0] = x[0], vec![1.0], 10.0, 1e-9, |x| x[0] >= 2.0).unwrap();
        assert!((time - 2f64.ln()).abs() < 1e-6, "{time}");
        assert!(until(|x, out| out[0] = -x[0], vec![1.0], 3.0, 1e-9, |x| x[0] >= 2.0).is_none());
    }

    #[test]
    fn a_fast_part_does_not_spoil_the_slow_one() {
        // The first variable follows the second within the time 1e-6, the second grows at rate 1.
        let field = |_: f64, [x, y]: [f64; 2]| ([-1e6 * (x - y), y], [[-1e6, 1e6], [0.0, 1.0]]);
        let time = stiff_until(field, [5.0, 1.0], 1e-6, |[x, y]| y > 1.5 && x >= 2.0);
        assert!((time - 2f64.ln()).abs() < 1e-3, "{time}");
    }
}
