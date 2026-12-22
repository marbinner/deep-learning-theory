---
type: result
summary: In simulations of a multiscale single-index model with three and four levels, online SGD on the squared loss recovers the planted filters in fewer of ten runs than on the correlation loss, and least often at the largest patch size.
rigor: empirical
provenance: published
source: "[[bruna2026multiscale]]"
locator: "Section 7, Figure 2 and Table 1"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Multiscale single-index model (definition)]]", "[[Planted filters of a multiscale single-index model uniform on the sphere]]", "[[Information exponent one at every level of a multiscale single-index model]]", "[[Student with the levels and activations of a multiscale single-index target]]", "[[Uniform initialization on the upper half-sphere]]", "[[Online batches from the data distribution]]"]
uses: ["[[Squared loss]]", "[[Correlation loss]]"]
models: ["[[Multiscale single-index model]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Role of depth in feature learning]]"]
review: draft
---

Train a [[Student with the levels and activations of a multiscale single-index target|student of the same form]] on a [[Multiscale single-index model (definition)|multiscale single-index model]] with $L$ levels, patch size $s$ and a centred and rescaled GELU activation, by online SGD on fresh batches, all levels together, from [[Uniform initialization on the upper half-sphere|uniform filters with non-negative overlaps]]. Compare the [[correlation loss]] with the [[squared loss]] at the same learning rate and the same number of samples, a constant times $s^{L-1}$ for $L > 2$. Count a run as a success if the smallest overlap is above $0.75$ in absolute value at the end. Out of ten runs each:

| Levels $L$ | Patch size $s$ | Correlation loss | Squared loss |
|---|---|---|---|
| 2 | 16, 32, 64 | 10, 10, 10 | 9, 10, 8 |
| 3 | 16, 32, 64 | 10, 10, 10 | 5, 6, 3 |
| 4 | 16, 32, 64 | 5, 6, 3 | 2, 1, 0 |

With two levels both losses recover the filters in almost every run. With three and four levels the squared loss succeeds in fewer runs than the correlation loss at every size, and in the fewest at the largest patch size.

```quote
We verify that, as expected, the correlation loss achieves recovery at roughly $O(d^{K-1})$ samples, whereas the MSE loss fails to recover the planted parameters as $K>2$ and $d$ increases, relative to the correlation setting. [...] We also report the raw success fraction across all seeds in Table 1. As expected, the success probability decays with $K$.
```

## Method

The target's filters are independent uniform draws from the unit sphere. The student's filters are drawn in the same way, and a filter whose overlap is negative is replaced by its negative. The batches have $64$ samples, and the learning rate for one batch is $64\, \eta_0\, s^{-L/2}$ with $\eta_0 = 0.1$ for two and four levels and $\eta_0 = 0.05$ for three. The number of samples is $640\, s^{2}$ for three levels and $96\, s^{3}$ for four. For two levels it is set relative to $s \log^2 s$, with the constant $512$ (Section 7 and Table 1).

## Remarks

- **The reason the source gives is an estimate, not a proof.** The squared loss differs from the correlation loss by the average of the squared output of the student. The gradient of that term does not depend on the target and fluctuates by an amount of the order of $s^{-1/2}$ at a random start. The part of the gradient that carries the target is of the order of $s^{-(L-1)/2}$, which is smaller once $L > 2$ (Section 2.2 and Section 7).
- [[dai2026multiscale]] report the same comparison at one input dimension, $16{,}777{,}216$, with two, three, four and six levels and ten runs: only with two levels do both losses recover the filters reliably (Appendix A, Figure 3).
- The runs start with all overlaps non-negative, so the success rates are conditional on that. The curves of Figure 2 of the source show the better half of the runs; the table counts all of them.
- The experiments do not show that the squared loss fails for more than two levels at every budget. They use one budget for each size, and no theorem covers this case in either direction.
