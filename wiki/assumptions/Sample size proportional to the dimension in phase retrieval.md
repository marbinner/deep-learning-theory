---
type: assumption
summary: The number of measurements in the phase retrieval problem is on the order of the dimension, at least a fixed multiple of it, and the dimension is large enough.
axis: regime
source: "[[wang2021taf]]"
locator: "Theorem 1, the proviso after Eq. (24); Section V, the first paragraph"
models: ["[[Phase retrieval]]"]
review: draft
---

Under [[Phase retrieval (definition)|phase retrieval]], the number $n$ of measurements is on the order of the input dimension $d$: it satisfies $n \ge \varrho\, d$ for a fixed numerical constant $\varrho > 0$, and the dimension $d$ is large enough for the concentration the analysis uses. The source states this as the proviso of its Theorem 1, its number of measurements at least a fixed multiple of its dimension, and says the sample complexity is "theoretically order optimal" against the information limit of uniqueness; it does not take a limit in which the dimension grows, so this is a condition on one finite problem whose dimension is large, not an asymptotic regime.

```quote
with $\rho={1}/{10}$ (or any sufficiently small positive constant), provided that $m\geq c_{1}|\accentset{{\cc@style\underline{\mskip 9.5mu}}}{\mathcal{I}}_{0}|\geq c_{2}n$ for some numerical constants $c_{1},\,c_{2}>0$, and sufficiently large $n$.

[...]

Theorem 1 asserts that: i) TAF reconstructs the solution $\bm{x}$ exactly as soon as the number of equations is about the number of unknowns, which is theoretically order optimal.
```

> [!notation]
> - $\varrho$ — the numerical constant of the sample size: the number of measurements is at least $\varrho$ times the dimension.

## Remarks

- The source writes the signal `x`, the inputs `a_i`, the dimension `n` and the number of measurements `m`, and its proviso is `m >= c_1 |underline{I}_0| >= c_2 n`; this note writes the dimension $d$, the number of measurements $n$ and the constant $\varrho$, with the wiki's symbols. The source's `c_1` bounds the size of the index set kept out of the initialization and `c_2` the sample size; this note records only the sample-size half, which is the part of the proviso that is a condition on the regime.
- The condition fixes only that the number of measurements is a fixed multiple of the dimension, for a dimension large enough; it says nothing about an algorithm. It differs from [[Sample size above the dimension in phase retrieval]], which is the condition $n \gtrsim d \log d$ that makes the phase retrieval objective strongly convex in the benign region, and from [[Proportional growth of the sample and the input dimension]], which is the limit in which the dimension and the number of measurements grow together with their ratio fixed.
- [[Truncated amplitude flow recovers phase retrieval exactly at a sample size proportional to the dimension]] holds under it: that theorem is stated for a number of measurements proportional to the dimension and a dimension large enough, which is exactly this condition.