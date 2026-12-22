---
type: assumption
summary: "The largest variance among the input directions, to the power q+1, is vanishingly small against the product of the variances of the q directions in the target."
axis: data
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Learning order from the data distribution]]"]
review: draft
---

The inputs have independent coordinates with the variances $\gamma_j>0$, whose sum is one and whose largest value is $\gamma_{\max}$. The target depends on the coordinates in a set $\mathcal{S}$ with $q$ elements. Let $\mu=\prod_{i\in\mathcal{S}}\gamma_i$. In a sequence of such problems

$$\frac{\gamma_{\max}^{\,q+1}}{\mu}\to0 .$$

> [!notation]
> - $\gamma_j$ — the variance of the $j$-th input coordinate, and $\gamma_{\max}$ the largest one.
> - $\mathcal{S}$ — the set of the input coordinates in the target.
> - $q$ — the number of these coordinates.
> - $\mu$ — the product of the variances of these coordinates.

## Remarks

- As $\mu\le\gamma_{\max}^q$, it forces the largest variance and $\mu$ to go to zero.
- For equal variances $\gamma_j=1/d$ the ratio is $1/d$. If $\gamma_j$ is proportional to $j^{-\alpha}$ and the target is on fixed coordinates, it holds for $0<\alpha\le1$ as $d$ grows, for $\alpha=1$ only at the rate $1/\log d$. For $\alpha>1$ it fails, because the first coordinate keeps a fixed share of the variance.
- It also fails if the variances are fixed and the target moves to coordinates of smaller and smaller variance.

> [!notation]
> - $\alpha$ — the exponent of a power law of the variances.
