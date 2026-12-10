---
type: assumption
aliases: [Single-index teacher with a Hermite expansion]
summary: The target is a single-index model; the network's activation has a Hermite expansion starting at degree 1 with a non-zero first coefficient and decaying higher ones.
axis: target
source: "[[moniri2023theory]]"
locator: "Conditions 2.2, 2.3 and 2.4"
review: draft
---

The target is a single-index model $f_\star(x) = g(v_\star^\top x)$ on a standard Gaussian input, where $v_\star$ is an unknown direction and $g$ is the teacher's link function, which has a Hermite expansion with no decay condition on its coefficients. The network's activation has a Hermite expansion $\sum_{j \ge 1} a_j \mathrm{He}_j$ with $\mathrm{He}_j$ the $j$-th Hermite polynomial, its first coefficient satisfies $a_1 \ne 0$, and its higher coefficients decay as $a_j^2\, j! \le C_1 j^{-3/2 - \omega}$ for some $C_1, \omega > 0$. The index of the first non-zero Hermite coefficient of the link is its [[Information exponent|information exponent]].

```quote
We let $f_{\star}:\mathbb{R}^{d}\to\mathbb{R}$ be $f_{\star}({\bm{x}})=\sigma_{\star}({\bm{x}}^{\top}\boldsymbol{\beta}_{\star})$ for all ${\bm{x}}$ [...] The coefficients satisfy $c_{1}\neq 0$ and $c_{k}^{2}k!\leq Ck^{-\frac{3}{2}-\omega}$ for some $C,\omega>0$ and for all $k\geq 1$.
```

> [!notation]
> - $g$ — the link function of the single-index target, a Hermite series with no decay condition on its coefficients.
> - $v_\star$ — the direction of the single-index target.
> - $a_j$ — the $j$-th Hermite coefficient of the network's activation; its first few are written $a_1, a_2, \dots$ and $a_1 \ne 0$.
> - $\mathrm{He}_j$ — the $j$-th Hermite polynomial.
> - $C_1$ — a constant in the decay condition on the Hermite coefficients.
> - $\omega$ — the exponent of the decay of the Hermite coefficients. Here $\omega$ is a decay exponent, not a growth order.

## Remarks

- The first non-zero Hermite coefficient controls how many samples are needed to find the direction: a target whose expansion starts at degree $j$ needs more than $d^j$ samples for online SGD, which is why [[ren2024learning]] and [[moniri2023theory]] place their results by the degree at which the link starts.
- [[moniri2023theory]] needs the activation's first coefficient $a_1 \ne 0$ for the spikes of [[One gradient step adds a spike per degree to the feature matrix]] to appear; the source observes that if the teacher link instead has a zero first Hermite coefficient, so its information exponent is greater than one, the one gradient step changes nothing asymptotically and the learned direction loses alignment with the target.
- The source writes the link as `σ` with a star, its direction as a beta with a star, the activation coefficients as `c` with a subscript, and the decay constants as `C` and `ω`; this note writes the link $g$, the direction $v_\star$, the coefficients $a_j$ and the decay constants $C_1, \omega$, because the wiki reserves those letters for other quantities.