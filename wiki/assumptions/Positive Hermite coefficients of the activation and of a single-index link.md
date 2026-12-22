---
type: assumption
summary: "The label is a function of one projection of a Gaussian input, and that function and the activation of the network have only positive Hermite coefficients."
axis: [architecture, target]
source: "[[gerbelot2026singular]]"
locator: "Eq. (2.1) and Assumption 1, Sections 2 and 3"
implies: ["[[Labels from a single-index teacher]]"]
review: draft
---

The label is $y = q(\xi^\top x)$ for a unit vector $\xi$ and a link function $q$. The activation $\varphi$, its derivative and $q$ have finite second moments under a standard Gaussian variable. Their coefficients $c_k$ and $q_k$ in the normalized Hermite polynomials are positive for every degree $k \ge 0$.

```quote
The functions $\sigma,\sigma^{\prime}$ and $\varphi$ are in $L^{2}(\mu)$. For each $k\geq 0$, $\sigma_{k}>0$ and $\varphi_{k}>0$.
```

> [!notation]
> - $q$ — the link function of the target; $q_k$ is its Hermite coefficient of degree $k$.
> - $\xi$ — the direction of the target, a unit vector.
> - $c_k$ — the Hermite coefficient of degree $k$ of the activation.

## Remarks

- A positive linear coefficient $q_1$ means that the target has [[Information exponent|information exponent]] one after its mean is removed.
- The source writes the activation as `\sigma` and the link function as `\varphi`.
