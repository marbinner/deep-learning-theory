//! Linearized dynamics at zero readout. Each hidden unit has its own
//! parameters. In block form the Hessian is [F, -C; -Cᵀ, 0] where the rows
//! of C have disjoint supports. Store their squared lengths, not C itself.
//! The full trajectory projects exactly onto (readout, C * hidden shift).
#[derive(Debug, Clone)]
pub struct Expansion {
    /// Negative sample gradient of the readout.
    pub force: Vec<f64>,
    /// Sample second moments of the scaled activations in row-major order.
    pub gram: Vec<f64>,
    /// Diagonal of C Cᵀ.
    pub strength: Vec<f64>,
    /// C times the known hidden displacement from the stationary reference.
    pub offset: Vec<f64>,
}

#[derive(Clone, Copy, Debug)]
pub struct Forecast {
    pub anchored: usize,
    pub unanchored: usize,
    pub training: usize,
}

/// A displacement of the affine trajectory. Hidden block j is the jth
/// row of C times hidden_multiplier[j].
pub struct Direction<'a> {
    pub readout: &'a [f64],
    pub hidden_multiplier: &'a [f64],
    pub squared_norm: f64,
    pub quadratic: f64,
    pub anchored: f64,
    pub training: f64,
}

impl Direction<'_> {
    pub fn growth(&self, step: f64) -> f64 {
        if self.squared_norm == 0. {
            1.
        } else {
            (1. + 2. * step * self.quadratic / self.squared_norm).max(1.)
        }
    }

    /// Replace q + h by hypot(q,h) + h for q > 0, keeping the offset.
    /// Rationalize when h is negative to avoid cancellation.
    pub fn positive(&self, correction: f64) -> f64 {
        let q = self.quadratic;
        if q <= 0. {
            return self.anchored;
        }
        let norm = q.hypot(correction);
        let drop = if correction < 0. {
            q * (q / (norm - correction))
        } else {
            norm + correction
        };
        drop + (self.anchored - q)
    }

    /// The last argument is the third directional derivative divided
    /// by six. The two corrections use the same displacement.
    pub fn scores(&self, step: f64, cubic: f64) -> [f64; 3] {
        [
            self.anchored,
            self.anchored - cubic,
            self.anchored - (1. + 3. / self.growth(step)) * cubic,
        ]
    }
}

impl Expansion {
    /// Visit the projected displacements in order until the callback
    /// returns true or the time limit is reached.
    pub fn visit(&self, step: f64, horizon: usize, mut inspect: impl FnMut(usize, Direction<'_>) -> bool) {
        let m = self.force.len();
        assert!(m > 0 && step > 0.);
        assert_eq!(self.gram.len(), m * m);
        assert_eq!(self.strength.len(), m);
        assert_eq!(self.offset.len(), m);
        let mut multiplier = vec![0.; m];
        let mut a = vec![0.; m];
        let mut s = vec![0.; m];
        // Negative Hessian times the displacement in the readout block.
        let mut response = vec![0.; m];
        for t in 1..=horizon {
            for j in 0..m {
                multiplier[j] += step * a[j];
                s[j] += step * self.strength[j] * a[j];
                a[j] += step * (self.force[j] + response[j]);
            }
            for ((r, row), x) in response.iter_mut().zip(self.gram.chunks_exact(m)).zip(&s) {
                *r = x - row.iter().zip(&a).map(|(f, y)| f * y).sum::<f64>();
            }
            let mut squared_norm = 0.;
            let mut curvature = 0.;
            let mut offset = 0.;
            let mut linear = 0.;
            for j in 0..m {
                squared_norm += a[j] * a[j] + self.strength[j] * multiplier[j] * multiplier[j];
                curvature += a[j] * (s[j] + response[j]) * 0.5;
                offset += a[j] * self.offset[j];
                linear += a[j] * self.force[j];
            }
            if inspect(
                t,
                Direction {
                    readout: &a,
                    hidden_multiplier: &multiplier,
                    squared_norm,
                    quadratic: curvature,
                    anchored: curvature + offset,
                    training: curvature + linear,
                },
            ) {
                break;
            }
        }
    }

    /// No labels, population losses or training trajectories are queried
    /// while iterating this map. A miss is coded as horizon + 1.
    pub fn predict<const N: usize>(&self, step: f64, levels: [f64; N], horizon: usize) -> [Forecast; N] {
        assert!(levels.iter().all(|&v| v > 0.));
        let miss = horizon + 1;
        let mut out = [Forecast {
            anchored: miss,
            unanchored: miss,
            training: miss,
        }; N];
        let mut left = 3 * N;
        self.visit(step, horizon, |t, z| {
            for (pred, &r) in out.iter_mut().zip(&levels) {
                for (slot, value) in [
                    (&mut pred.anchored, z.anchored),
                    (&mut pred.unanchored, z.quadratic),
                    (&mut pred.training, z.training),
                ] {
                    if *slot == miss && value >= r {
                        *slot = t;
                        left -= 1;
                    }
                }
            }
            left == 0
        });
        out
    }
}
