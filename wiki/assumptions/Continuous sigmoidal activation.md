---
type: assumption
summary: The activation is continuous and sigmoidal, with limit zero at minus infinity and limit one at plus infinity.
axis: architecture
source: "[[mukerjee2026approximation]]"
locator: "Definition 2.1 and Theorem 2.3"
implies: ["[[Continuous activation]]", "[[Bounded measurable sigmoidal activation]]"]
review: draft
---

The activation $\varphi$ is a continuous function of one real variable with limit $0$ as its argument tends to $-\infty$ and limit $1$ as it tends to $+\infty$. It is the usual sigmoid, with one level at each end; monotonicity is not required.

```quote
Definition 2.1 (Sigmoidal function) . A bounded measurable function $\sigma:\mathbb{R}\to\mathbb{R}$ is called sigmoidal if

$$\lim_{t\to-\infty}\sigma(t)=0\quad\text{and}\quad\lim_{t\to+\infty}\sigma(t)=1.$$

[...]

Let $\sigma:\mathbb{R}\to\mathbb{R}$ be a continuous sigmoidal function and $f:[0,1]^{d}\to\mathbb{R}$ be continuous.
```

## Remarks

- The definition does not require monotonicity. The logistic function and the hyperbolic tangent, after an affine change of its output, are the usual examples.
- A continuous sigmoidal activation is continuous and bounded measurable sigmoidal, so it meets [[Continuous activation]] and [[Bounded measurable sigmoidal activation]]. The converse does not hold: a bounded measurable sigmoidal activation may be discontinuous.
