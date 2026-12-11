---
type: result
summary: In the perceptron theory with a probe at a nonzero angle to the teacher, the exponential frontier crosses over to a power law at a smallest fraction of the data that can be kept.
rigor: heuristic
provenance: published
source: "[[sorscher2022beyond]]"
locator: "Section 3 and Figure 2"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Labels from a single-index teacher]]", "[[Linearly separable data]]", "[[Maximum-margin classifier]]", "[[Proportional asymptotics]]"]
independent-of: ["initialization"]
about: ["[[Data pruning and scaling laws]]"]
models: ["[[Perceptron]]"]
review: draft
---

In the setting of [[Pareto-optimal data pruning beats power-law scaling in the perceptron]], let the probe's weight vector make a nonzero angle $\omega$ with the teacher's, so that the ranking of examples by their margin under the probe is not the ranking by their margin under the teacher. Then the Pareto frontier of the test error against the number of retained examples falls exponentially at first, but crosses over to a power law: there is a smallest fraction of the data that can be kept, and retaining fewer examples than that does not lower the test error any further. At $\omega = 10^{\circ}$ the smallest fraction is 24 per cent of the data, and at $\omega = 20^{\circ}$ it is 46 per cent; it tends to zero as $\omega$ tends to zero.

> [!notation]
> - $\omega$ — the angle between the probe's weight vector and the teacher's.

```quote
As a result our theory, confirmed by simulations, predicts that under nonzero angles $\theta$, the Pareto optimal lower envelope of test error over both $\alpha_{\text{tot}}$ and $f$ initially scales exponentially as a function of $\alpha_{\text{prune}}=f\alpha_{\text{tot}}$ but then crosses over to a power law (Fig. BCD). Indeed, at any given nonzero $\theta$, our theory reveals that as $\alpha_{\text{tot}}$ (and therefore $\alpha_{\text{prune}}$) becomes large, one cannot decrease test error any further by retaining less than a minimum fraction $f_{\text{min}}(\theta)$ of all available data. For example when $\theta=10^{\circ}$ ($\theta=20^{\circ}$) one can do no better asymptotically than pruning down to 24% ($46\%$) of the total data (Fig. CD).
```

## Derivation

The statement is a consequence of the same replica saddle-point equations as [[Pareto-optimal data pruning beats power-law scaling in the perceptron]]. With an angle $\omega$ between the probe and the teacher, the examples that the probe calls hard are near the probe's decision boundary, and for large $\omega$ they can be far from the teacher's. As the fraction kept tends to zero the retained data approach the probe's boundary, the information that each new example carries about the teacher tends to zero, and the test error returns to a power law. The source computes the smallest fraction from the overlap between the probe and the teacher (Appendix A.7).

## Remarks

- The angle $\omega$ is the source's `theta`. The source writes `f_min(theta)` for the smallest fraction and `alpha_tot`, `alpha_prune` for the ratios of examples to parameters.
- The statement is about the test error of the maximum-margin classifier on the pruned data. It is not a statement about the accuracy of a deep network trained on the pruned data.
