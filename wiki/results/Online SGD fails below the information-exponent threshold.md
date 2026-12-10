---
type: result
summary: For a single-index target on Gaussian inputs and the squared loss, online SGD from a random start fails to find the direction when the sample size is below a threshold set by the information exponent.
rigor: proved
kind: theorem
provenance: published
source: "[[benarous2021online]]"
locator: "Theorem 1.4, applied through Proposition 2.1"
models: ["[[Single-index models]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Single-index target with additive noise]]", "[[Squared loss]]", "[[Spherical online SGD]]", "[[Uniform initialization on the upper half-sphere]]", "[[Sample size a polynomial multiple of the dimension]]"]
independent-of: [architecture]
about: ["[[Information exponent]]"]
review: draft
---

Let the inputs be isotropic Gaussian, the labels a single-index target with additive noise, and the loss the squared loss. Train the parameter by spherical online SGD from the uniform initialization on the upper half-sphere, with $n = \alpha_d d$ samples and learning rate $\eta$, and let $\kappa$ be the information exponent ([[Information exponent (definition)]]). If $\alpha_d \ll 1$ when $\kappa = 1$, $\alpha_d \ll \log d$ when $\kappa = 2$, and $\alpha_d \ll d^{\kappa-2}$ when $\kappa \ge 3$, with $\eta d = O(1)$ when $\kappa \le 2$ and $\eta d = O(\alpha_d^{-1/2})$ when $\kappa \ge 3$, then the largest correlation reached during the run tends to zero in probability and in $L^p$ for every $p \ge 1$.

```quote
Our second result is the corresponding lower bound on the sample complexity required for exiting the search phase with a given information exponent. Theorem 1.4. Suppose that Assumptions A and B hold and that the population loss has information exponent $k\geq 1$. If $(\alpha_{N},\delta_{N})$ are such that
- ($k=1,2$:) $\alpha_{N}\ll\alpha_{c}(N,k)$ and $\delta_{N}=O(1)$
- ($k\geq 3$:) $\alpha_{N}\ll\alpha_{c}(N,k)$ and $\delta_{N}=O(\alpha_{N}^{-1/2})$,
then the online SGD with step size parameter $\delta_{N}$, started from $X_{0}\sim\mu_{N}$, will have $$\sup_{t\leq M}|m_{N}(X_{t})|\to 0\,,\qquad\mbox{in probability, {and in \(L^{p}\) for every \(p\geq 1\)}}\,.$$
```

## Proof

The source proves the general refutation for a population loss that is a function of the correlation, under Assumptions A and B (Theorem 1.4). Proposition 2.1 shows that the single-index target on standard Gaussian inputs with the squared loss meets these assumptions, as in [[Online SGD recovers a rank-one parameter at a sample size set by the information exponent]]. The threshold on $\alpha_d$ is $1$ for $\kappa=1$, $\log d$ for $\kappa=2$ and $d^{\kappa-2}$ for $\kappa\ge3$.

## Remarks

- The source writes the dimension `N`, the sample size `M`, their ratio `α_N`, the step-size parameter `δ_N` and the information exponent `k`; this note writes $d$, $n$, $\alpha_d$, the learning rate $\eta$ and $\kappa$, with $\eta d$ in place of the source's step-size parameter.
- Together with the upper bound, this result makes the thresholds sharp up to the logarithmic factors: recovery is possible above the threshold and impossible below it, for the same algorithm and the same setting.
- The lower bound covers a wider range of learning rates than the upper bound, as the source notes: the refutation holds for every $\eta$ in the stated range, not only in the narrow window where the recovery proof works.
