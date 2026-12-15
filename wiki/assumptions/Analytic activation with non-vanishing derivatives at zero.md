---
type: assumption
summary: The activation is analytic with polynomially bounded derivatives, non-zero Gaussian mean slope, and non-zero derivatives at zero.
axis: architecture
source: "[[dandi2024benefits]]"
locator: "Theorem 3.2"
review: draft
---

The activation $\varphi$ is analytic, each of its derivatives grows at most polynomially, its derivative has non-zero expectation under a standard normal variable, and every derivative of $\varphi$ at zero is non-zero:

$$\mathbb{E}\bigl[\varphi'(z)\bigr] \ne 0, \qquad \varphi^{(k)}(0) \ne 0 \quad \text{for all } k \in \mathbb{N},$$

where $z \sim \mathcal{N}(0,1)$.

```quote
Suppose further that the activation function $\sigma$ is analytic, with polynomially bounded derivatives satisfying $\mathbb{E}_{z\sim\mathcal{N}(0,1)}\left[\sigma^{\prime}(z)\right]\neq 0$ and $\sigma^{k}(0)\neq 0\ \forall k\in\mathbb{N}$.
```

> [!notation]
> - $z$ — a standard normal variable.

## Remarks

- The source writes the activation as `\sigma` and its $k$-th derivative at zero as `\sigma^k(0)`; this note writes $\varphi$ for the activation, as the wiki does, and $\varphi^{(k)}$ for the derivative.
- The condition rules out activations with a zero of some derivative at the origin. In Appendix A.5 the source uses these non-vanishing conditions, together with non-zero target moments, to show that the function giving the second-step overlap is not identically zero.
