---
type: assumption
summary: The labels are a link function of one unknown direction of a Gaussian input, plus independent additive noise.
axis: target
source: "[[benarous2021online]]"
locator: "Eq. (2.1), Section 2.1 and Proposition 2.1"
implies: ["[[Label whose mean depends on one hidden direction]]"]
review: draft
---

The labels are $y = q(v_\star^\top x) + \varepsilon$ for an input $x \sim \mathcal{N}(0, I_d)$, a unit direction $v_\star$, a link function $q$ that is differentiable almost everywhere with derivative of at most polynomial growth, and additive noise $\varepsilon$ that is independent of $x$, has mean zero and finite variance, and has finite moment of order $4+\iota$ for some $\iota>0$.

```quote
Let $v_{0}\in\mathbb{S}^{N-1}$ be a fixed unit vector and suppose that we are given some (possibly non-linear) activation function $f:\mathbb{R}\to\mathbb{R}$, some feature vectors $(a^{\ell})_{\ell=1,...,M}$, and with these, $M$ noisy responses of the form $$y^{\ell}=f(a^{\ell}\cdot v_{0}){+\epsilon^{\ell}}\,.$$ [...] where $(\epsilon^{\ell})^{\ell}$ are additive errors. [...] Let us focus our discussion on the most studied regime, namely where $(a^{\ell})$ are i.i.d. standard Gaussian vectors in $\mathbb{R}^{N}$; for the $(\epsilon^{\ell})$ we only assume they are i.i.d. mean zero with finite $4+\delta$-th moment for some $\delta>0$. [...] Suppose that the activation function, $f$, is differentiable a.e. and that $f^{\prime}$ has at most polynomial growth.
```

> [!notation]
> - $q$ — the link function of the single-index target; the paper writes it `f`.
> - $v_\star$ — the direction of the single-index target; the paper writes it `v_0`.
> - $\varepsilon$ — the additive label noise.
> - $\iota$ — the extra moment exponent, so that the noise has finite moment of order $4+\iota$.

## Remarks

- The source calls the link an activation function because the target is a single-layer network with that activation. This note writes it $q$ and calls it the link function of the target.
- The condition on the noise is the source's: mean zero, finite variance and a finite moment of order four plus a positive margin. The source writes the noise `ε` with an index, the direction `v_0`, the features `a` and the input dimension `N`; this note writes $\varepsilon$, $v_\star$, $x$ and $d$, and $\iota$ for the moment exponent, because `δ` is the failure probability of another statement on the page.
- For the squared loss, this target gives the population loss of [[The information exponent of a single-index target is its first non-zero Hermite degree]].
