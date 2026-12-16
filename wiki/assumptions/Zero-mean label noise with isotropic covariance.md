---
type: assumption
summary: The label-noise vector of the training labels has mean zero and covariance sigma squared times the identity matrix.
axis: target
source: "[[yang2022sample]]"
locator: "Section 4"
review: draft
---

The label-noise vector $\varepsilon \in \mathbb{R}^n$ of the $n$ training examples has mean zero and covariance $\sigma^2 I_n$.

```quote
Consider the following setting: given $N$ observations $\mathbf{X}\in\mathbb{R}^{N\times d}$, the responses $\mathbf{y}\in\mathbb{R}^{N}$ are generated from a linear model $\mathbf{y}=\mathbf{X}\bm{\theta}^{*}+\bm{\epsilon}$, where $\bm{\epsilon}\in\mathbb{R}^{N}$ is zero-mean noise with $\mathbb{E}\left[\bm{\epsilon}\bm{\epsilon}^{\top}\right]=\sigma^{2}\mathbf{I}_{N}$.
```

> [!notation]
> - $\varepsilon$ — the zero-mean label-noise vector with covariance $\sigma^2 I_n$.

## Remarks

- The source assumes only zero mean and covariance $\sigma^2 I_n$; it does not assume that the noise is Gaussian.
- The source writes the noise vector `$\bm{\epsilon}$`, the sample size `$N$` and the identity `$\mathbf{I}_{N}$`; this note writes $\varepsilon$, $n$ and $I_n$.
