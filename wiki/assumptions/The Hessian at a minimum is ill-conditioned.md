---
type: assumption
summary: "At a minimum the Hessian is positive semi-definite with a few large eigenvalues, and every other eigenvalue is below the top one divided by a power of the parameter count."
axis: objective
source: "[[zhu2019anisotropic]]"
locator: "Section 3.2, Proposition 1, condition (1)"
review: draft
---

Let $H$ be the $p\times p$ positive semi-definite Hessian at a minimum, with eigenvalues $\lambda_1\ge\lambda_2\ge\dots\ge\lambda_p\ge0$. For some constant $k\ll p$ and some $\beta>\frac{1}{2}$,

$$\lambda_1>0,\qquad \lambda_{k+1},\lambda_{k+2},\dots,\lambda_p<\lambda_1 p^{-\beta}.$$

```quote
(1) $H$ is ill-conditioned.
Let $\lambda_{1}\geq\lambda_{2}\geq\dots,\geq\lambda_{D}\geq 0$ be the eigenvalues of $H$ in descent order, and for some constant $k\ll D$ and $d>\frac{1}{2}$,

$$\lambda_{1}>0,\qquad\lambda_{k+1},\lambda_{k+2},\dots,\lambda_{D}<\lambda_{1}D^{-d};$$
```

> [!notation]
> - $\lambda_1$ — the largest eigenvalue of $H$.
> - $\beta$ — the decay exponent of the remaining eigenvalues; the source writes it `$d$`, which the wiki reserves for the input dimension.

## Remarks

- The source's `D` is the dimension of parameter space, which is the wiki's $p$; its exponent `d` is written $\beta$ here so as not to collide with the input dimension.
- The condition is one of the two hypotheses of [[Anisotropic noise aligned with an ill-conditioned Hessian escapes faster than isotropic noise]]; it describes the shape of the curvature at the minimum.
