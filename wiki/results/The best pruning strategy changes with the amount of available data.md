---
type: result
summary: In the perceptron theory, keeping the easiest examples is better when data are scarce and keeping the hardest is better when data are abundant.
rigor: heuristic
provenance: published
source: "[[sorscher2022beyond]]"
locator: "Section 3, Figure 1B and 1C"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Labels from a single-index teacher]]", "[[Linearly separable data]]", "[[Maximum-margin classifier]]", "[[Proportional asymptotics]]"]
independent-of: ["initialization"]
about: ["[[Data pruning and scaling laws]]"]
models: ["[[Perceptron]]"]
review: draft
---

In the setting of [[Pareto-optimal data pruning beats power-law scaling in the perceptron]], the compression strategy that gives the lowest test error at a fixed number of retained examples depends on the number of examples available before pruning. With few initial examples, keeping the examples with the largest margins under the probe — the easiest examples — gives the lower test error. With many initial examples, keeping the examples with the smallest margins — the hardest examples — does. The switch between the two strategies becomes sharper at smaller compression levels.

```quote
Interestingly though, for small $\alpha_{\text{tot}}$, keeping the hardest examples performs worse than random pruning [...] However, for large $\alpha_{\text{tot}}$, keeping the hardest examples performs substantially better than random pruning [...] It turns out keeping the easiest rather than hardest examples is a better pruning strategy when $\alpha_{\text{tot}}$ is small (Fig. C). [...] Note the transition between optimal strategies becomes sharper at small fractions $f$ of data kept.
```

## Derivation

The statement comes from the same replica saddle-point equations as [[Pareto-optimal data pruning beats power-law scaling in the perceptron]] (Appendix A of the source, in particular Appendix A.8). The test error is computed for a pruning window that keeps the examples in an interval of the margin, and the location of the interval is optimized for each number of retained examples. The optimum moves from the easy end to the hard end as the number of retained examples grows.

## Remarks

- The source writes the ratio of initial examples to parameters as `alpha_tot`; this note calls the initial number of examples $n$ and the number of weights $p$, so `alpha_tot` is $n/p$.
- The statement is about the margin under a probe, not about a notion of difficulty fixed in advance: the same example can be easy for one probe and hard for another.
- The source reports that a ResNet-18 trained on pruned subsets of CIFAR-10 with an EL2N score shows the same switch (Figure 1D). That is an observation on a deep network and not part of the perceptron calculation.
