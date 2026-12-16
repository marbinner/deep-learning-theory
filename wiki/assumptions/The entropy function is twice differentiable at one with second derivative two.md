---
type: assumption
summary: The entropy function of a phi-divergence is twice continuously differentiable near 1, with value and first derivative zero there and second derivative two.
axis: objective
source: "[[kuhn2025distributionally]]"
locator: "Section 8.1, Assumption 8.3"
review: draft
---

The entropy function $g:\mathbb{R}\to(-\infty,\infty]$ of the phi-divergence ambiguity set is twice continuously differentiable on a neighborhood of $1$ and satisfies

$$g(1)=0,\qquad g'(1)=0,\qquad g''(1)=2.$$

```quote
The entropy function $\phi$ is twice continuously differentiable on a neighborhood of $1$ with $\phi(1)=\phi^{\prime}(1)=0$ and $\phi^{\prime\prime}(1)=2$.
```

> [!notation]
> - $g$ — the convex entropy function defining the divergence; the source writes it `\phi`.
> - $u$ — the argument of $g$, a density ratio; the source writes it `t`.

## Remarks

- The source writes the entropy function as `\phi`; this note writes $g$, following [[f-divergence]], because $\varphi$ is the activation function in the wiki's notation.
- The normalization $g''(1)=2$ is arbitrary but simplifies the Taylor expansion; the source notes that subtracting a linear term makes $g'(1)=0$ without changing the divergence (Section 8.1). The condition is on the `objective` part of the setup because it restricts the loss of the DRO objective through the divergence.
- The [[Chi-squared divergence|chi-squared divergence]] has entropy function $(u-1)^2$, which satisfies these conditions with $g''(1)=2$. The [[Cressie-Read divergence|Cressie-Read family]] at `k = 2` has entropy function $(u-1)^2/2$ and second derivative $1$: it is half of this chi-squared divergence and does not satisfy these conditions without rescaling.
