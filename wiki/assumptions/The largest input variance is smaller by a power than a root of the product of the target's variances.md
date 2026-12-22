---
type: assumption
summary: "The largest variance among the input directions, to the power q+1, is at most a power above one of the product of the variances of the q directions in the target."
axis: data
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Learning order from the data distribution]]"]
implies: ["[[The largest input variance is small against a root of the product of the target's variances]]"]
review: draft
---

The inputs have independent coordinates with the variances $\gamma_j>0$, whose sum is one and whose largest value is $\gamma_{\max}$. The target depends on the coordinates in a set $\mathcal{S}$ with $q$ elements. Let $\mu=\prod_{i\in\mathcal{S}}\gamma_i$. For some $\beta>0$

$$\gamma_{\max}^{\,q+1}\le\mu^{1+\beta} .$$

> [!notation]
> - $\gamma_j$ — the variance of the $j$-th input coordinate, and $\gamma_{\max}$ the largest one.
> - $\mathcal{S}$ — the set of the input coordinates in the target.
> - $q$ — the number of these coordinates.
> - $\mu$ — the product of the variances of these coordinates.
> - $\beta$ — a positive number that says how much smaller the largest variance is than a root of $\mu$.

## Remarks

- As $\mu\le\gamma_{\max}^q$, it forces $\beta\le1/q$. Equal variances $\gamma_j=1/d$ have $\beta=1/q$.
- In a sequence of problems with a fixed $\beta$ and $\mu\to0$ it implies [[The largest input variance is small against a root of the product of the target's variances]], where the ratio may go to zero at any rate.
- If $\gamma_j$ is proportional to $j^{-\alpha}$ and the target is on fixed coordinates, it holds for $0<\alpha\le1$ and every $\beta<1/q$ once $d$ is large, and fails for $\alpha>1$.
- It fails if the variances are fixed and the target moves to coordinates of smaller and smaller variance.

> [!notation]
> - $\alpha$ — the exponent of a power law of the variances.
