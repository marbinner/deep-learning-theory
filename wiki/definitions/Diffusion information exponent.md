---
type: definition
kind: quantity
summary: The lowest order of the statistics of the noised data that the denoising gradient of a single-neuron denoiser can use, which sets how many samples online SGD needs to find a planted direction.
source: "[[bardone2026theory]]"
locator: "Section 4.1"
review: draft
---

Let the noised data at one noise level have density $\rho_\tau$ with respect to the standard Gaussian on $\mathbb{R}^d$, and let this density depend on the input only through its projection on one unit direction $v$. Let $c_k(\rho_\tau)$ be the coefficient of degree $k$ of its expansion in Hermite polynomials, and let $c_k(F_\varphi)$ be that of the function

$$F_\varphi(r) = \varphi''(r) - \varphi'(r)\varphi(r) - \varphi(r) - \varphi'(r)\, r ,$$

which drives the denoising gradient of a [[Single-neuron denoiser with a skip connection|single-neuron denoiser]] with activation $\varphi$. The **diffusion information exponent** $\kappa$ is the smallest integer $k \ge 1$ for which both $c_k(\rho_\tau)$ and $c_{k-1}(F_\varphi)$ are not zero.

```quote
We define $k^{\star}$, the diffusion information exponent, as the smallest integer $k$ such that the $k$-th Hermite coefficient of the likelihood ratio and the $(k-1)$-th Hermite coefficient of $F_{\sigma}$ are both non-zero.
```

> [!notation]
> - $\kappa$ — the diffusion information exponent.
> - $\rho_\tau$ — the density of the noised data with respect to the standard Gaussian, at diffusion time $\tau$.
> - $\tau$ — the diffusion time, which fixes the noise level. It is not the training time $t$.
> - $v$ — the unit direction along which the noised data differ from a standard Gaussian.
> - $F_\varphi$ — the effective nonlinearity of the denoising gradient.
> - $r$ — a real number: the preactivation of the neuron.
> - $c_k$ — the coefficient of degree $k$ of a function in the basis of Hermite polynomials.

## Remarks

- It plays the part that the [[Information exponent (definition)|information exponent]] plays for a single-index target. There the integer is read off the target; here it is read off the data distribution and the activation together, since the target of the denoiser is the score of the data.
- For data whose only structure is a direction of larger variance the exponent is $2$, if the activation makes $c_1(F_\varphi)$ not zero. For data with a unit-variance non-Gaussian direction of the kind in [[Mixed cumulant data with one covariance spike and one cumulant spike]] and no covariance spike it is $4$, if $c_3(F_\varphi)$ is not zero (Section 4.1 and Appendix B.5 of the source). For an activation without that coefficient the exponent is larger.
- The source calls the integer `k^\star` and the diffusion time `t`; it uses `τ` for the training time. This wiki keeps $t$ for the training time.
