---
type: assumption
summary: The training samples are independent draws from one distribution, and the label noise around the regression function is sub-Gaussian with a fixed parameter.
axis: [data, target]
source: "[[raskutti2014earlystop]]"
locator: "Section 2.1, Eqs. (1) and (2)"
review: draft
---

The training examples $(x_i, y_i)$, $i = 1, \dots, n$, are independent draws from a joint distribution on $\mathcal{X} \times \mathbb{R}$. The labels are

$$y_i = f^\star(x_i) + \varepsilon_i,$$

where $f^\star(x) = \mathbb{E}[y \mid x]$ is the regression function, and the noise $\varepsilon_i$ has mean zero, is independent from example to example, and is sub-Gaussian with parameter $\sigma$:

$$\mathbb{E}\left[\exp(t\varepsilon_i)\right] \le \exp\left(\frac{t^2\sigma^2}{2}\right) \qquad \text{for all } t \in \mathbb{R}.$$

```quote
In the
problem of non-parametric regression with random design, we observe
$n$ samples of the form $\{(x_{i},y_{i}),i=1,\ldots,n\}$, each drawn independently from some joint distribution
on the Cartesian product $\mathcal{X}\times\mathbb{R}$, and our goal is to
estimate the regression function $f^{*}$. Equivalently, we observe
samples of the form
[...]
where $w_{i}:\,=y_{i}-f^{*}(x_{i})$ is a zero-mean noise random variable.
Throughout this paper, we assume that the random variables $w_{i}$ are
sub-Gaussian with parameter $\sigma$, meaning that
[...]
```

> [!notation]
> - $\varepsilon_i$ — the noise added to the label of example $i$; the source writes it as a symbol of its own.

## Remarks

- The source writes the target as `f^{*}` and the noise as `w_{i}`; this note writes $f^\star$ and $\varepsilon_i$.
- Sub-Gaussianity controls the tails, not only the variance: the parameter $\sigma$ is the one in the moment bound, and the noise may have variance smaller than $\sigma^2$. This is stronger in the tails than [[Additive label noise with mean zero]], which fixes the variance but assumes no distribution, and it does not require the noise to be independent of the input.
- The design points are drawn independently from one distribution, so the condition is the random-design setting. The source's Theorem 1 also covers a fixed design, where its statement conditions on a particular realization of the inputs and only the noise part of this condition is needed.
