---
type: assumption
aliases: [Gaussian noise]
summary: The label noise is normally distributed with mean zero and a fixed variance, independently of the input.
axis: target
source: "[[muthukumar2020harmless]]"
locator: "Section 2"
review: draft
---

The label of each example is its noiseless value plus a noise term that is drawn from the normal distribution with mean zero and variance $\sigma^2$, independently of the input and independently for each example.

```quote
We consider covariate-response pairs $(\mathbf{X}_{i},Y_{i}\in\mathbb{R}^{p}\times\mathbb{R})_{i=1}^{n}$ and generative model $Y=\langle\mathbf{a}(\mathbf{X}),\,\bm{\alpha}^{*}\rangle+W$ for feature vector $\mathbf{a}(\mathbf{X})\in\mathbb{R}^{d}$ and Gaussian noise $W\sim\mathcal{N}(0,\sigma^{2})$ that is independent of $X$.
```

## Remarks

The condition is on the distribution of the noise alone. What the noiseless value is, a result says separately: the [[linear model with additive noise]] makes it linear in the input, and fixes the mean and the variance of the noise but not its distribution.
