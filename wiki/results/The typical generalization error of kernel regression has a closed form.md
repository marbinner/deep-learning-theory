---
type: result
summary: The typical generalization error of kernel regression equals a sum over the kernel's eigenmodes, each mode's error a function of its eigenvalue, the sample size and the ridge penalty, with the target entering through its power in each mode.
rigor: heuristic
provenance: published
source: "[[canatar2021spectral]]"
locator: "Eq. (4)"
assumes: ["[[Additive label noise with mean zero]]", "[[Squared loss]]", "[[Kernel ridge regression (definition)]]", "[[Exact minimizer of the training objective]]"]
independent-of: [data, initialization]
quantity: ["[[Out-of-sample prediction risk]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel regression learning curves]]"]
review: draft
---

Let the labels be $y_i = f^\star(x_i) + \varepsilon_i$ with [[Additive label noise with mean zero|additive noise]] of variance $\sigma^2$, and let $\hat f_\lambda$ be the [[Kernel ridge regression (definition)|kernel ridge regression]] fit with the [[exact minimizer of the training objective|exact minimizer]] of the penalized [[Squared loss|squared loss]]. Let $\mu_\rho$ be the eigenvalues of the kernel integral operator with respect to the distribution of the inputs, with orthonormal eigenfunctions $\psi_\rho$, and let $\chi_\rho = \sqrt{\mu_\rho}\,\psi_\rho$ be the feature map, so that the target is $f^\star = \sum_\rho w_\rho^\star \chi_\rho$. Write $\vartheta$ for the solution of the implicit equation

$$\vartheta = \lambda + \sum_\rho \frac{\vartheta\, \mu_\rho}{\vartheta + n\, \mu_\rho},$$

and $\zeta$ for $\zeta = \sum_\rho \frac{n\, \mu_\rho^2}{(\vartheta + n\, \mu_\rho)^2}$. Then the risk $R$ of the fit, averaged over the draw of the sample, is

$$R = \frac{1}{1-\zeta}\sum_\rho \frac{\mu_\rho}{(\vartheta + n\, \mu_\rho)^2}\left(\vartheta^2 (w_\rho^\star)^2 + \sigma^2 n\, \mu_\rho\right),$$

in the limit in which the sample size grows; the formula describes the typical behavior of the fit, and the source reports that it fits average learning curves well already at a few samples. The error is the sum of a term independent of the noise and a term that fully captures its effect.

```quote
We emphasize that in our setting the target function does not have to be in the RKHS. [...] With this setup, we calculate the generalization error of kernel regression for any kernel and data distribution to be (Methods and Supplementary Note 2): [...] We note that the generalization error is the sum of a $\sigma$-independent term and a $\sigma$-dependent term, the latter of which fully captures the effect of noise on generalization error. [...] Formally, this equation describes the typical behavior of kernel regression in a thermodynamic limit that involves taking $P$ to infinity. In this limit, variations in kernel regression's performance due to the differences in how the training set is formed, which is assumed to be a stochastic process, become negligible.
```

> [!notation]
> - $\rho$ — the index of the modes of the kernel, ordered by decreasing eigenvalue.
> - $E_\rho$ — the normalized error of the kernel eigenmode with eigenvalue $\mu_\rho$, divided by the target's power in it.
> - $\mu_\rho$ — the $\rho$-th eigenvalue of the kernel integral operator with respect to the distribution of the inputs, in the Mercer decomposition of the kernel; the source writes it as a symbol of its own.
> - $\psi_\rho$ — the orthonormal eigenfunction of the kernel integral operator that belongs to $\mu_\rho$.
> - $\chi_\rho$ — the feature map of the kernel, $\chi_\rho = \sqrt{\mu_\rho}\,\psi_\rho$; the source writes it as a symbol of its own.
> - $w_\rho^\star$ — the coefficient of the target function $f^\star$ in the feature basis of the kernel.
> - $\vartheta$ — the solution of the implicit equation above; the source writes it as a symbol of its own.
> - $\zeta$ — the sum above; the source writes it as a symbol of its own.

## Derivation

In the source, Methods and its Supplementary Note 2: the fit is written in the feature basis, the average over the training set is taken with the replica trick, a Gaussian approximation to the average in feature space exploits the orthogonality of the features, and the saddle point is evaluated under a replica-symmetric ansatz. The result is the typical behavior in the limit in which the sample size grows.

## Remarks

- The source writes the sample size with a capital letter, the eigenvalues, the target coefficients, the implicit solution and the sum each as a symbol of its own, and the generalization error as `E_g`; this note writes $n$, $\mu_\rho$, $w_\rho^\star$, $\vartheta$, $\zeta$ and $R$, because $\eta$ is the learning rate, $\lambda$ the ridge penalty and `E` is free but $R$ is the risk in this wiki's notation. The objective of the source, a scaled sum of squares plus half the squared Hilbert norm, has the same minimizer as the objective of [[Kernel ridge regression (definition)]] with penalty $\lambda$ up to a factor.
- The source assumes all eigenvalues strictly positive for the presentation and treats the case of zero eigenvalues in its Supplementary Notes 1 and 2; a target with power in a zero-eigenvalue mode acts effectively as noise ([[canatar2021spectral]], Results, third heuristic).
- The formula is for the typical behavior over the draw of the sample; the variance of the learning curve over datasets is significant at small sample size and decays as the sample grows (source, Results, first section).
- [[bordelon2020spectrum]] derive the same kind of per-mode error for the same estimator from a continuous approximation and from a replica calculation, which give identical learning curves (Proposition 3 of that paper); the two derivations differ in the approximation each makes.
- The error is a sum of modal errors, $R = \sum_\rho \mu_\rho (w_\rho^\star)^2 E_\rho$ with $E_\rho$ the normalized error of mode $\rho$ (source, Methods, equation (14)); [[Modes with larger kernel eigenvalues have smaller error in kernel regression]] orders the $E_\rho$.