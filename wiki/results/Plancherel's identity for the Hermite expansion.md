---
type: result
summary: The inner product of two square-integrable functions of a Gaussian input is the sum over multi-indices of the product of their Hermite coefficients, weighted by the factorial of the multi-index.
rigor: proved
kind: proposition
provenance: published
source: "[[odonnell2014analysis]]"
locator: "Proposition 11.36"
assumes: ["[[Isotropic Gaussian covariates]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Hermite coefficient]]", "[[Probabilists' Hermite polynomials]]"]
about: ["[[Hermite polynomials]]"]
review: draft
---

Let the inputs be [[isotropic Gaussian covariates]], $Z \sim \mathcal{N}(0, I_d)$, and let $f$ and $g$ be functions of $Z$ with $\mathbb{E}[f(Z)^2] < \infty$ and $\mathbb{E}[g(Z)^2] < \infty$, with Hermite coefficients $\hat f_\alpha$ and $\hat g_\alpha$. Then

$$\mathbb{E}\bigl[f(Z)\,g(Z)\bigr] = \sum_{\alpha} \alpha!\,\hat f_\alpha\,\hat g_\alpha,$$

where the sum runs over multi-indices. In particular $\mathbb{E}[f(Z)^2] = \sum_{\alpha} \alpha!\,\hat f_\alpha^2$, and for a function of zero mean, $\operatorname{Var}(f(Z)) = \sum_{\alpha \ne 0} \alpha!\,\hat f_\alpha^2$.

```quote
Proposition 11.36. The Hermite coefficients of $f\in L^2(\mathbb{R}^n,\gamma)$ satisfy the formula $$\hat f(\alpha)=\langle f,h_\alpha\rangle,$$ and for $f,g\in L^2(\mathbb{R}^n,\gamma)$ we have the Plancherel formula $$\langle f,g\rangle=\sum_{\alpha\in\mathbb{N}^n}\hat f(\alpha)\hat g(\alpha).$$
```

> [!notation]
> - $\alpha$ — a multi-index, a vector of non-negative integers.
> - $g$ — a second square-integrable function of the Gaussian input.
> - $\hat g_\alpha$ — the Hermite coefficient of $g$ at the multi-index $\alpha$.

## Proof

In the source, Proposition 11.36. Expand both functions in the complete orthonormal basis of [[The Hermite polynomials are a complete orthogonal basis of the Gaussian space]], $f = \sum_\alpha \hat f_\alpha \mathrm{He}_\alpha$ and $g = \sum_\beta \hat g_\beta \mathrm{He}_\beta$. The inner product of the partial sums converges to the inner product of $f$ and $g$, and by the orthogonality $\mathbb{E}[\mathrm{He}_\alpha\mathrm{He}_\beta] = \alpha!\,\delta_{\alpha\beta}$ of [[Probabilists' Hermite polynomials]] only the terms with $\alpha = \beta$ survive, which gives the formula. The sum converges absolutely, which the source does not state: in the source's normalization $\sum_\alpha \lvert \hat f(\alpha)\hat g(\alpha)\rvert \le \lVert f\rVert_2\lVert g\rVert_2$ by Cauchy–Schwarz and Bessel's inequality for the orthonormal basis, and $\hat f(\alpha)\hat g(\alpha) = \alpha!\,\hat f_\alpha\hat g_\alpha$. In the source's normalization his coefficient is $\langle f, \mathrm{He}_\alpha/\sqrt{\alpha!}\rangle = \sqrt{\alpha!}\,\hat f_\alpha$, so his sum over the products of coefficients is the sum above with the factor $\alpha!$.

## Remarks

- This is the Gaussian analogue of Parseval's identity for Fourier series: the norm of a function is the sum of the squared coefficients, each weighted by the factorial of its multi-index. The weight is what the monic normalization of $\mathrm{He}_\alpha$ carries; with the orthonormal polynomials the identity reads $\mathbb{E}[fg] = \sum_\alpha \hat f(\alpha)\hat g(\alpha)$ without it.
- The terms of different multi-indices are orthogonal, so the decomposition separates degrees: the squared norm of the part of $f$ of total degree $k$ is $\sum_{\lvert\alpha\rvert = k} \alpha!\,\hat f_\alpha^2$, and the parts add up to the whole.
- The statement is about square-integrable functions of a Gaussian input and fixes no target, architecture or algorithm; that is why those parts are listed under `independent-of`.