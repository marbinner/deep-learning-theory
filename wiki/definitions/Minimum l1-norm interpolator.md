---
type: definition
kind: procedure
axis: algorithm
summary: The parameter vector of smallest l1 norm among those that fit the training data exactly.
source: "[[li2021minimum]]"
locator: "Section 1.2, Eq. (4)"
review: draft
---

Given training inputs $X \in \mathbb{R}^{n \times p}$ and labels $y \in \mathbb{R}^n$, the **minimum $\ell_1$-norm interpolator** is

$$\hat\theta = \arg\min_{\theta \in \mathbb{R}^p} \lVert \theta \rVert_1 \quad \text{subject to} \quad X\theta = y .$$

It is defined when the constraint set is nonempty, which in particular is the case when $p > n$ and $X$ has full row rank. It is the limit of the lasso as the penalty goes to zero.

```quote
Among all possible interpolators, the focal point of this paper is the minimum $\ell_{1}$-norm intepolator,
which enjoys the smallest $\ell_{1}$-norm as defined below

$\displaystyle\widehat{\bm{\theta}}^{\mathsf{Int}}\coloneqq\arg\!\min_{\bm{\theta}\in\mathbb{R}^{p}}\|\bm{\theta}\|_{1}\qquad\text{subject to}\quad y_{i}=\langle\bm{x}_{i},\,\bm{\theta}\rangle,~~1\leq i\leq n.$
```

## Remarks

- The source writes the estimator as `\widehat{\bm{\theta}}^{\mathsf{Int}}`; this note writes $\hat\theta$, as the wiki writes any estimator computed from the sample.
- The minimum $\ell_1$ norm is not the minimum Euclidean norm: for the same training data the two select different interpolants, and the risk curves of the two can have a different number of peaks.
