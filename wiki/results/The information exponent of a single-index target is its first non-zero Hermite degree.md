---
type: result
summary: For a single-index target on Gaussian inputs and the squared loss, the information exponent is the degree of the first non-zero Hermite coefficient of the link.
rigor: proved
kind: corollary
provenance: published
source: "[[benarous2021online]]"
locator: "Proposition 2.1 and Corollary 2.2"
models: ["[[Single-index models]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Single-index target with additive noise]]", "[[Squared loss]]"]
independent-of: [architecture, initialization, algorithm, regime]
quantity: ["[[Information exponent (definition)]]"]
about: ["[[Information exponent]]"]
review: draft
---

Let the inputs be standard Gaussian, the labels a single-index target with additive noise and link $q$, and the loss the squared loss. Let $u_j = \mathbb{E}[q(z)h_j(z)]$ be the $j$-th Hermite coefficient of $q$, with $z$ standard normal. Then the information exponent ([[Information exponent (definition)]]) $\kappa$ of the population loss is the smallest $j \ge 1$ with $u_j \ne 0$. In particular, $\kappa = 1$ if and only if $u_1 \ne 0$; $\kappa = 2$ if and only if $u_1 = 0$ and $u_2 \ne 0$; and $\kappa \ge 3$ if and only if $u_1 = u_2 = 0$.

```quote
Suppose that the features $(a^{\ell})$ are i.i.d. standard Gaussian vectors, and the errors $(\epsilon^{\ell})$ are i.i.d. mean zero, variance $C_{\epsilon}$ and with finite $4+\delta$-th moment for some $\delta>0$. Suppose that the activation function, $f$, is differentiable a.e. and that $f^{\prime}$ has at most polynomial growth. Then $$\Phi(x)=\phi_{f}(m(x))\qquad\mbox{where}\qquad\phi_{f}(m):=2\sum_{j=0}^{\infty}(u_{j}(f))^{2}(1-m^{j})+C_{\epsilon}\,,$$ and where $u_{j}$ are as in (2.3). Furthermore, Assumptions A and B hold. [...] The information exponent of $f$ is $1$ if and only if $u_{1}(f)\neq 0$. [...] The information exponent of $f$ is $2$ if and only if $u_{1}(f)=0$ and $u_{2}(f)\neq 0$ [...] The information exponent of $f$ is at least $3$ if and only if $u_{1}(f)=u_{2}(f)=0$.
```

> [!notation]
> - $u_j$ — the $j$-th Hermite coefficient of the link function, $u_j = \mathbb{E}[q(z)h_j(z)]$.
> - $h_j$ — the $j$-th Hermite polynomial.
> - $z$ — a standard normal random variable.

## Proof

In the source, Proposition 2.1 gives the population loss of the squared error as a function of the correlation, $\Phi(x) = \psi(s(x))$ with $\psi(s) = 2\sum_j u_j^2 (1 - s^j)$ plus a constant. Its derivative of order $j$ at the equator $s = 0$ vanishes for $j < \kappa$ and is non-zero at $j = \kappa$, the smallest $j$ with $u_j \ne 0$; the coefficient of that term is negative, so that is the information exponent. Corollary 2.2 records the first three cases.

## Remarks

- The source writes the link as `f`, its Hermite coefficients as `u_j(f)`, the correlation as `m(x)`, the population loss as `Φ(x)` and its function of the correlation as `φ_f`; this note writes the link $q$, the coefficients $u_j$, the correlation $s$, the population loss $\Phi$ and its function $\psi$.
- The first coefficient is the one that matters for a link with a non-zero linear part: for example, a ReLU, a sigmoid or the identity link has $u_1 \ne 0$ and information exponent one, while the quadratic link $q(z) = z^2 - 1$ has $u_1 = 0$ and $u_2 \ne 0$ and information exponent two (Section 2.1 of the source).
- The statement is for the squared loss on standard Gaussian inputs; another loss or another input distribution gives another population loss and another exponent. The source computes the exponent of generalized linear models, online PCA, spiked tensor models and Gaussian mixtures in Section 2.
