---
type: result
summary: For a single-index target on Gaussian inputs and the squared loss, online SGD from a random start recovers the direction once the sample size exceeds a threshold set by the information exponent.
rigor: proved
kind: theorem
provenance: published
source: "[[benarous2021online]]"
locator: "Theorem 1.3, applied through Proposition 2.1"
models: ["[[Single-index models]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Single-index target with additive noise]]", "[[Squared loss]]", "[[Spherical online SGD]]", "[[Uniform initialization on the upper half-sphere]]", "[[Sample size a polynomial multiple of the dimension]]"]
independent-of: [architecture]
about: ["[[Information exponent]]"]
review: draft
---

Let the inputs be isotropic Gaussian, the labels a single-index target with additive noise, and the loss the squared loss. Train the parameter by spherical online SGD from the uniform initialization on the upper half-sphere, with $n = \alpha_d d$ samples and learning rate $\eta$ satisfying $\alpha_d^{-1} \ll \eta d \ll \alpha_d^{-1/2}$, and let $\kappa$ be the information exponent ([[Information exponent (definition)]]). If $\alpha_d \gg 1$ when $\kappa = 1$, $\alpha_d \gg (\log d)^2$ when $\kappa = 2$, and $\alpha_d \gg d^{\kappa-2}(\log d)^2$ when $\kappa \ge 3$, then the correlation of the parameter with the truth tends to one in probability and in $L^p$ for every $p \ge 1$. The source's Proposition 2.1 verifies its Assumptions A and B in this setting.

```quote
We then have the following. Theorem 1.3. Suppose that Assumptions A and B hold and that the population loss has information exponent $k$. Let $M=\alpha_{N}N$ with $\alpha_{N}$ growing at most polynomially in $N$. If $(\alpha_{N},\delta_{N})$ satisfy $\alpha_{N}^{-1}\ll\delta_{N}\ll\alpha_{N}^{-1/2}$ and
- ($k=1$:) $\alpha_{N}\gg\alpha_{c}(N,1)$
- ($k=2$:) $\alpha_{N}\gg\alpha_{c}(N,2)\cdot\log N$
- ($k\geq 3$:) $\alpha_{N}\gg\alpha_{c}(N,k)\cdot(\log N)^{2}$
then online SGD with step size parameter $\delta_{N}$ started from $X_{0}\sim\mu_{N}$, will have $$m_{N}(X_{M})\to 1\,,\qquad\mbox{in probability, {and in \(L^{p}\) for every \(p\geq 1\)}}\,.$$
```

## Proof

The source proves the general theorem for a population loss that is a function of the correlation, under Assumptions A and B (Theorem 1.3). Proposition 2.1 shows that a single-index target on standard Gaussian inputs with the squared loss has a population loss of that form, and that Assumptions A and B hold when the link is differentiable almost everywhere with derivative of at most polynomial growth and the noise has finite moment of order $4+\iota$. The threshold on $\alpha_d$ is $1$ for $\kappa=1$, $\log d$ for $\kappa=2$ and $d^{\kappa-2}$ for $\kappa\ge3$.

## Remarks

- The source writes the dimension `N`, the sample size `M`, their ratio `α_N`, the step-size parameter `δ_N` and the information exponent `k`; this note writes $d$, $n$, $\alpha_d$, the learning rate $\eta$ and $\kappa$, with $\eta d$ in place of the source's step-size parameter.
- The thresholds are stated up to the logarithmic factors shown: the source's Theorem 1.4 shows that they are optimal up to $(\log d)^2$.
- The theorem is asymptotic in the dimension and holds for the online algorithm that draws a fresh sample at every step. It does not say what several passes over a fixed sample do.
