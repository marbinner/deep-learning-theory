---
type: result
summary: In gradient descent runs with up to twenty units, the fraction reaching a spurious local minimum rose with the network size, and none was found once the trained network had at least two more units than the target.
rigor: empirical
provenance: published
source: "[[safran2018spurious]]"
locator: "Section 3, Tables 1 and 2"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Realizable target of a two-layer ReLU network]]", "[[Two-layer ReLU network with a unit readout]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Gaussian initialization of the hidden weights scaled by the target width]]"]
models: ["[[Two-layer network]]"]
shows: ["[[Spurious local minimum]]"]
supports: ["[[Mild over-parameterization removes spurious local minima in two-layer ReLU networks]]"]
review: draft
---

On the objective of [[Two-layer ReLU networks have spurious local minima]], the source ran gradient descent from random initializations for every pair of widths $(q, m)$ with $q \le 20$ and $m \in \{q, \dots, 20\}$, 1000 runs for each pair. In these runs the fraction that converged close to a spurious local minimum increased with the network size, and no spurious local minimum was found once $m \ge q+2$ with $m \le 20$.

```quote
As the tables demonstrate, the probability of converging to a spurious local minimum increases rapidly with $k,n$, and suggests that it eventually become overwhelming as long as $n\approx k$. However, on a positive note, mild over-parameterization seems to remedy this, as no local minima were found for $n\geq k+2$ where $n\leq 20$, and local minima for $n=k+1$ are much more scarce than for $n=k$.
```

## Method

The inputs are standard Gaussian and the target has $q$ orthonormal weight vectors, as in [[Isotropic Gaussian covariates]] and [[Realizable target of a two-layer ReLU network]]; the trained network is a [[Two-layer ReLU network with a unit readout]] of width $m$ under the [[Squared loss|squared loss]]. Each run starts from a different random initialization, the [[Gaussian initialization of the hidden weights scaled by the target width|Gaussian initialization with covariance one over the target width]] that the source calls standard Xavier initialization (Section 3). The step size is fixed at $0.1$, and a run stops when the gradient norm with respect to every $w_i$ is at most $10^{-9}$. Candidate points with objective value below $10^{-3}$ are ignored as likely global minima. For each remaining candidate the source verifies the conditions of its Lemmas 1 and 2, which certify that a local minimum lies within a distance of at most $2 \cdot 10^{-6}$ of the point; points that are equivalent under a permutation of the units and of the input coordinates are identified.

The table reports, for each pair, the percentage of the 1000 runs that reached a certified spurious local minimum, the average smallest Hessian eigenvalue at those points, and the average objective value there. The fraction runs from $0.3\%$ at $q=m=6$ to $94\%$ at $q=m=20$; for $m=q+1$ it is smaller, and for $m \ge q+2$ it is zero up to $m=20$.

## Remarks

- The finding is an observation about the runs that were made, not a theorem: the paper says explicitly that local minima might still exist for larger sizes than it tried, and that the zero for $m \ge q+2$ may not persist (Section 3).
- The source's width of the trained network is `n` and the width of the target is `k`; here they are $m$ and $q$, because $k$ is an index or a count in this wiki.
- The step size and the stopping rule are part of the method and not conditions of the statement: another step size need not reach the same points, and the source reports it, so it is not listed under `unreported`. The initialization is the condition [[Gaussian initialization of the hidden weights scaled by the target width]]. The widths are the runs that were made, pair by pair, and the statement names them rather than a condition on the regime, because the source reports each pair separately.