---
type: assumption
summary: The first-layer weights of a two-layer network start from a centred Gaussian distribution of small variance and are trained, and the second-layer weights are random signs that stay fixed.
axis: initialization
source: "[[basri2019convergence]]"
locator: "Section 3.1"
review: draft
---

The first-layer weights of the two-layer network are drawn independently from a centred Gaussian distribution with a small variance, the same for every coordinate, and are trained. Each second-layer weight is $1$ or $-1$ with equal probability, and stays at that value throughout training.

```quote
where we initialize the network with $\mathbf{w}_{r}(0)\sim{\cal N}(0,\kappa^{2}I)$. We further set $a_{r}\sim\text{Uniform}\{-1,1\}$ and maintain it fixed throughout the training.
```

## Remarks

The source writes the standard deviation of a first-layer weight as `\kappa`, and quotes from the work it builds on a bound that makes it small when the number of training examples is large.
