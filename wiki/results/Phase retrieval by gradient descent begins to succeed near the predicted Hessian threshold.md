---
type: result
summary: "In noiseless phase retrieval with one neuron, the success rate of gradient descent jumps from near zero to near one where a negative Hessian direction is predicted: 6 examples per dimension for GeLU, 3.6 for a quadratic-like activation."
rigor: empirical
provenance: published
source: "[[montanari2026phase]]"
locator: "Sections 4.1 to 4.3; Figures 2, 4, 5 and 7"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Full-batch training]]", "[[Phase retrieval (definition)]]", "[[Huber loss]]", "[[Trained hidden weights started uniformly on the unit sphere]]"]
uses: ["[[Gradient descent (definition)]]"]
models: ["[[Phase retrieval]]", "[[Single-index models]]"]
about: ["[[Data reuse in multi-index learning]]", "[[Grokking]]", "[[Learning the last hidden direction]]"]
shows: ["[[Grokking]]"]
review: draft
---

Fit one neuron by full-batch gradient descent with a Huber loss to noiseless labels $y = (x^\top\theta^\star)^2$, from a random unit vector, for at most 1000 steps. The dimensions are 1000, 2000, 3000 and 4000, with 60 runs for each setting. A run succeeds if the cosine of the angle between the weights and $\theta^\star$ is at least $1/2$ in absolute value at the end.

- The fraction of successful runs jumps from near zero to near one around $n/d = 6$ for the GeLU activation and around $n/d = 3.6$ for a bounded activation that is quadratic near zero. The thresholds $\omega_j(\infty)$ computed from the mean-field equations are about $6.05$ and $3.6$.
- In single runs with GeLU and $d = 5000$, the overlap stays near zero at $n/d = 5$. Above the threshold the gap between test and training error first grows and later falls, and this fall comes later the closer $n/d$ is to the threshold: after about 300 steps at $n/d = 10$ and about 100 steps at $n/d = 15$.

```quote
Both metrics exhibit a sharp phase transition around $\delta=6$ (for ${\sf GeLU}$) and $\delta=3.6$ (for $\mathsf{Quad}$) : the success rate (left panel) jumps from near zero to near one, while the final correlation (right panel) transitions from $\rho(T)\approx 0$ to $\rho(T)\approx 1$.
```

> [!notation]
> - $\theta^\star$ — the planted direction, a unit vector.
> - $\omega_j(\infty)$ — the predicted threshold for the ratio $n/d$ at long times.

## Method

Simulations by the source. The Huber loss has its corner at one. The learning rate was chosen on a grid for each activation: $1.5$ for GeLU and $0.25$ for the other, and $0.5$ in the single runs. A run ends early 100 steps after its overlap first reaches $0.9$, and also if the overlap changes by less than $0.01$ over 500 steps. The predicted thresholds are for the whole Hessian of the single unit. They come from the mean-field recursion for up to 25 steps, with Monte Carlo averages, and an extrapolation to long times by a polynomial in $1/t$.

## Remarks

- The threshold is far above what is needed to beat chance at all: a suitable algorithm reaches a non-zero overlap for $n/d > 1/2$ in this problem, a factor of about 12 less, and gradient descent from the best spectral start succeeds at a ratio about five times smaller than from a random start (Section 1, Figure 1).
- The mean-field theory gives the threshold and not the success of gradient descent: the runs last longer than the fixed number of steps that the theorems cover. The source notes that in these dimensions the two phases are not far apart in time.
- This gives an example of [[Grokking]] with a cause that can be computed: the late fall of the test error happens when the overlap with a hard direction becomes large.
