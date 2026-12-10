---
type: result
summary: For a smooth function of a Gaussian input, the moment against a Hermite polynomial is the expected derivative of the same order, so the Hermite coefficient is that derivative divided by the factorial.
rigor: proved
kind: lemma
provenance: published
source: "[[abbe2023leap]]"
locator: "Appendix B.3, after equation (13)"
assumes: ["[[Isotropic Gaussian covariates]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Probabilists' Hermite polynomials]]", "[[Hermite coefficient]]"]
about: ["[[Hermite polynomials]]"]
review: draft
---

Let $Z$ be a standard Gaussian variable, $Z \sim \mathcal{N}(0, 1)$, and let $f$ be a function of $Z$ that is $k$ times differentiable, whose derivatives up to order $k-1$ grow at most polynomially and whose $k$-th derivative satisfies $\mathbb{E}[\lvert f^{(k)}(Z)\rvert] < \infty$. Then

$$\mathbb{E}\bigl[f(Z)\,\mathrm{He}_k(Z)\bigr] = \mathbb{E}\bigl[f^{(k)}(Z)\bigr],$$

so the $k$-th [[Hermite coefficient|Hermite coefficient]] is $\hat f_k = \mathbb{E}[f^{(k)}(Z)]/k!$.

The source states this identity in one dimension. Its multi-index form is the note's coordinate-wise extension of that identity, which the Proof derives: for a multi-index $\alpha$ and a function of the Gaussian input $Z \sim \mathcal{N}(0, I_d)$ whose partial derivatives that appear satisfy the same growth conditions,

$$\mathbb{E}\bigl[f(Z)\,\mathrm{He}_\alpha(Z)\bigr] = \mathbb{E}\bigl[\partial^\alpha f(Z)\bigr], \qquad \hat f_\alpha = \frac{\mathbb{E}[\partial^\alpha f(Z)]}{\alpha!}.$$

```quote
By using that for Hermite polynomials $\mathbb{E}_{G}[{\rm He}_{k}(G)f(G)]=\mathbb{E}_{G}[f^{(k)}(G)]$ with $G\sim{\sf N}(0,1)$, we can show that
```

> [!notation]
> - $q$ — the link function of a single-index target.

## Proof

By the Rodrigues formula of [[Probabilists' Hermite polynomials]], $\mathrm{He}_k(z)\exp(-z^2/2) = (-1)^k \frac{\mathrm{d}^k}{\mathrm{d}z^k}\exp(-z^2/2)$. Integrating by parts $k$ times against the standard normal density,

$$\mathbb{E}\bigl[f(Z)\mathrm{He}_k(Z)\bigr] = \frac{1}{\sqrt{2\pi}}\int_{\mathbb{R}} f(z)\,\mathrm{He}_k(z)\,\exp\left(-\frac{z^2}{2}\right)\mathrm{d}z = \frac{1}{\sqrt{2\pi}}\int_{\mathbb{R}} f^{(k)}(z)\,\exp\left(-\frac{z^2}{2}\right)\mathrm{d}z = \mathbb{E}\bigl[f^{(k)}(Z)\bigr],$$

where the boundary terms of each integration by parts vanish because the Gaussian density decays faster than any polynomial while the derivatives of $f$ grow at most polynomially. Dividing by $k!$ gives the coefficient, by [[Hermite coefficient]]. For a multi-index, apply the one-dimensional identity coordinate by coordinate: the Gaussian measure is a product, $\mathrm{He}_\alpha(z) = \prod_j \mathrm{He}_{\alpha_j}(z_j)$, and the integrations by parts in different coordinates commute.

## Remarks

- The identity is what makes the Hermite coefficients readable as derivatives at the level of the population: the coefficient of degree $k$ is the expected $k$-th derivative, divided by $k!$. For a link function $q$ of a single-index target, it is the quantity that decides the [[Information exponent]]: the first $k$ with $\mathbb{E}[q^{(k)}(Z)] \ne 0$.
- The normalization matters in applications. Some notes of the wiki write the $k$-th Hermite coefficient as $\mathbb{E}[f(Z)\mathrm{He}_k(Z)]$, which is this identity's left side and $k!$ times $\hat f_k$; the [[Smooth activation with non-vanishing Hermite coefficients]] condition is stated with that normalization.
- The source states the identity as a known fact in the heuristic derivation of Appendix B.3 and uses it to compute the population gradients. The statement above gives the conditions under which the integrations by parts are justified, which the source leaves implicit.
- The identity holds for the probabilists' Hermite polynomials defined in [[Probabilists' Hermite polynomials]]; with the normalized polynomials $\mathrm{He}_k/\sqrt{k!}$ the right side carries the factor $1/\sqrt{k!}$.