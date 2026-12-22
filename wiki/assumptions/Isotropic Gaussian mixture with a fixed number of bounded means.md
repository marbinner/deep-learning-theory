---
type: assumption
aliases: [Gaussian projective data]
summary: "An input is one of a fixed number of class means of bounded norm plus isotropic Gaussian noise of constant variance, and the class fixes the label."
axis: data
source: "[[jagannath2026highdimensional]]"
locator: "Example 3.2, Section 9"
review: draft
---

There is a fixed number of components with fixed probabilities. An input is the mean of its component, a vector in $\mathbb{R}^d$ whose norm stays bounded as $d$ grows, plus noise drawn from $\mathcal{N}(0, \sigma_0^2 I_d)$ with a constant $\sigma_0 > 0$. The component determines the label. With one component of mean zero the inputs are isotropic Gaussian, and the labels can then come from teacher vectors.

```quote
At each step $\ell\geq 1$, we observe an i.i.d. pair $Y_{\ell}=(J_{\ell},X_{\ell})$ drawn from a $k$-component Gaussian mixture in $\mathbb{R}^{d}$,
[...]
with SNR $\lambda>0$, component means $\mu^{1},\dots,\mu^{k}\in\mathbb{R}^{d}$ of norm $O(1)$
```

> [!notation]
> - $\sigma_0$ — the standard deviation of the Gaussian noise in each coordinate of the input.

## Remarks

- The clusters overlap: the noise has a norm of order $\sqrt d$ and the means a norm of order one, but only the projections of the noise on a fixed number of directions matter to the loss.
- After division by $\sigma_0$ the noise has the first two moments that [[Class means plus independent noise coordinates with many moments]] asks for, and all its moments are finite.
