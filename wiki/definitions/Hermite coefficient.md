---
type: definition
kind: quantity
summary: The Hermite coefficient of a function of a Gaussian input at a multi-index is its projection on the corresponding Hermite polynomial, the coefficient of that polynomial in its expansion.
source: "[[odonnell2014analysis]]"
locator: "Definition 11.34 and Proposition 11.36"
review: draft
---

For a function $f$ of a standard Gaussian vector with $\mathbb{E}[f(Z)^2] < \infty$ and a multi-index $\alpha$, the **Hermite coefficient** $\hat f_\alpha$ is

$$\hat f_\alpha := \frac{\mathbb{E}\bigl[f(Z)\,\mathrm{He}_\alpha(Z)\bigr]}{\alpha!},$$

the coefficient of $\mathrm{He}_\alpha$ in the Hermite expansion $f = \sum_\alpha \hat f_\alpha\,\mathrm{He}_\alpha$, which converges in mean square for every such $f$ ([[The Hermite polynomials are a complete orthogonal basis of the Gaussian space]]). Definition 11.34 of the source names the coefficients and states this expansion; Proposition 11.36 gives the formula above, as the inner product of $f$ with the normalized polynomial. In one dimension the coefficient of $\mathrm{He}_k$ is $\hat f_k = \mathbb{E}[f(Z)\mathrm{He}_k(Z)]/k!$.

```quote
Definition 11.34. Every $f\in L^2(\mathbb{R}^n,\gamma)$ is uniquely expressible as $$f=\sum_{\alpha\in\mathbb{N}^n}\hat f(\alpha)h_\alpha,$$ where the real numbers $\hat f(\alpha)$ are called the Hermite coefficients of $f$ and the convergence is in $L^2(\mathbb{R}^n,\gamma)$; i.e., $$\left\lVert f-\sum_{\lvert\alpha\rvert\leq k}\hat f(\alpha)h_\alpha\right\rVert_2\to0\quad\text{as }k\to\infty.$$ This is called the Hermite expansion of $f$.
```

> [!notation]
> - $\hat f_\alpha$ — the Hermite coefficient of $f$ at the multi-index $\alpha$.

## Remarks

- The source states the coefficient as $\hat f(\alpha) = \langle f, \mathrm{He}_\alpha/\sqrt{\alpha!} \rangle$ (Proposition 11.36), the inner product with the normalized polynomial; this note's $\hat f_\alpha$ is $\hat f(\alpha)/\sqrt{\alpha!}$, and the two expansions are the same series. The moment $\mathbb{E}[f(Z)\mathrm{He}_k(Z)]$, which some notes of the wiki call the "$k$-th Hermite coefficient", is $k!$ times the coefficient defined here.
- The coefficient of degree zero is the mean, $\hat f_0 = \mathbb{E}[f(Z)]$, and the coefficients at the other multi-indices carry the fluctuations around it.
- A multilinear polynomial is its own Hermite expansion: its coefficients are its monomial coefficients, and every multi-index with an entry above one has coefficient zero (Remark 11.35 of the source).