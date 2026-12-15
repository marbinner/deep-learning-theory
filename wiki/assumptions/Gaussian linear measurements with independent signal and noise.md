---
type: assumption
summary: The measurement matrix has independent Gaussian entries with variance one over the signal dimension, and the signal and noise are independent of it with fixed marginal law.
axis: [data, target]
source: "[[thrampoulidis2016precise]]"
locator: "Section 2.2"
review: draft
---

The measurements follow the linear model $y = A\theta^\star + z$, where $A \in \mathbb{R}^{n \times p}$ has entries drawn independently from $\mathcal{N}(0, 1/p)$, the signal $\theta^\star \in \mathbb{R}^{p}$ has a distribution with one-dimensional marginals independent of $p$, and the noise $z \in \mathbb{R}^{n}$ has a distribution with one-dimensional marginals independent of $n$. Both $\theta^\star$ and $z$ are independent of $A$.

```quote
The entries of $\mathbf{A}\in\mathbb{R}^{m\times n}$ are i.i.d. $\mathcal{N}(0,\frac{1}{n})$. The normalization of the variance ensures that the rows of $\mathbf{A}$ are approximately unit-norm; this is necessary in order to properly define a signal-to-noise ratio. [...] The noise vector $\mathbf{z}\in\mathbb{R}^{m}$ follows a probability distribution $p_{\mathbf{z}}\in\mathbb{R}^{m}$ with one dimensional marginals that are independent of $n$. Also, it is independent of the measurement matrix $\mathbf{A}$.
```

> [!notation]
> - $A$ — the Gaussian measurement matrix in $\mathbb{R}^{n \times p}$, with entries of variance $1/p$.
> - $\theta^\star$ — the unknown signal vector in $\mathbb{R}^{p}$.
> - $z$ — the independent noise vector in $\mathbb{R}^{n}$.

## Remarks

- The source writes the signal dimension as `n`, the number of measurements as `m`, the signal as `\mathbf{x}_{0}` and the noise as `\mathbf{z}`; this note writes the dimension as $p$, the number of measurements as $n$ and the signal as $\theta^\star$.
- The condition allows non-Gaussian and heavy-tailed signals and noise; it asks only that their one-dimensional marginals be stable as the dimension grows. The squared error of the estimator is measured against the signal, $\lVert \hat\theta - \theta^\star \rVert^2/p$ in this notation.
- The source also assumes the loss and regularizer are proper, continuous and convex with a gradient growth condition ([[Convex loss and convex regularizer]]), and summarizes their expectations by two functionals ([[Summary functionals of the Moreau envelope]]).
