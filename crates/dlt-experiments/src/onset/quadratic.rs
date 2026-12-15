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

impl Expansion {
    /// No labels, population losses or training trajectories are queried
    /// while iterating this map. A miss is coded as horizon + 1.
    pub fn predict<const N: usize>(&self, step: f64, levels: [f64; N], horizon: usize) -> [Forecast; N] {
        let m = self.force.len();
        assert!(m > 0 && step > 0. && levels.iter().all(|&v| v > 0.));
        assert_eq!(self.gram.len(), m * m);
        assert_eq!(self.strength.len(), m);
        assert_eq!(self.offset.len(), m);
        let miss = horizon + 1;
        let mut out = [Forecast {
            anchored: miss,
            unanchored: miss,
            training: miss,
        }; N];
        let mut a = vec![0.; m];
        let mut s = vec![0.; m];
        // Negative Hessian times the displacement in the readout block.
        let mut response = vec![0.; m];
        let mut left = 3 * N;
        for t in 1..=horizon {
            for j in 0..m {
                s[j] += step * self.strength[j] * a[j];
                a[j] += step * (self.force[j] + response[j]);
            }
            for ((r, row), x) in response.iter_mut().zip(self.gram.chunks_exact(m)).zip(&s) {
                *r = x - row.iter().zip(&a).map(|(f, y)| f * y).sum::<f64>();
            }
            let mut curvature = 0.;
            let mut offset = 0.;
            let mut linear = 0.;
            for j in 0..m {
                curvature += a[j] * (s[j] + response[j]) * 0.5;
                offset += a[j] * self.offset[j];
                linear += a[j] * self.force[j];
            }
            for (pred, &r) in out.iter_mut().zip(&levels) {
                for (slot, value) in [
                    (&mut pred.anchored, curvature + offset),
                    (&mut pred.unanchored, curvature),
                    (&mut pred.training, curvature + linear),
                ] {
                    if *slot == miss && value >= r {
                        *slot = t;
                        left -= 1;
                    }
                }
            }
            if left == 0 {
                break;
            }
        }
        out
    }
}
