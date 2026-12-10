---
type: assumption
aliases: [Large size hierarchy, Severe separation of the two sizes]
summary: One of the two sizes, the number of samples or the number of parameters, is taken much larger than the other, and the limit is taken in which the smaller size is finite and the larger grows.
axis: regime
source: "[[bahri2024explaining]]"
locator: "Section 2.2.1 and Section 2.3.2"
review: draft
---

One of the two sizes is much larger than the other, and the scaling of the loss is taken in the limit in which the larger size grows while the smaller stays finite: either $p \gg n \gg 1$ or $1 \ll n \ll p$, where $n$ is the number of training examples and $p$ the number of parameters. The source writes these two limits as `P\gg D\gg 1` and `1\ll D\ll P` (or `1\ll P\ll D`).

```quote
Consider the double limit of an overparameterized model with large training set size, $P\gg D\gg 1$. [...] We now would like to analyze the scaling behavior of our linear model in the resolution-limited regimes, that is the scaling with $P$ when $1\ll P\ll D$ and the scaling with $D$ when $1\ll D\ll P$.
```

## Remarks

- The source uses the hierarchy to separate the regimes: with $p \gg n$ the model interpolates the training data and the dataset size is what limits the loss, while with $n \gg p$ the model is pinned at as many points as it has parameters and the parameter count is what limits it. In each limit one size is effectively infinite and the other is grown.
- This is stronger than [[More parameters than samples]] or [[More samples than parameters]] alone, which say only which size is larger. A statement under this condition says that the hierarchy itself is part of the setting, and the predicted scaling holds while it is maintained.
- The source reports a breakdown of the predicted scaling when the hierarchy is lost, as the smaller size grows and the two become comparable (Section 4.1).
