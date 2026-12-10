---
type: result
summary: In random feature regression with Gaussian inputs, a covariate shift that is harder in the order of shift strength has a larger squared bias, and a larger limiting test risk when the label noise is small enough.
rigor: proved
kind: corollary
provenance: published
source: "[[tripuraneni2021covariate]]"
locator: "Cor. 5.8"
assumes: ["[[Gaussian covariates with a training and a test covariance]]", "[[Equal scale of the training and the test covariances]]", "[[Isotropic Gaussian target coefficients]]", "[[Random features model (definition)]]", "[[Gaussian first-layer weights]]", "[[Exact minimizer of the training objective]]", "[[Proportional asymptotics]]"]
quantity: ["[[Risk under a covariate shift]]"]
about: ["[[Distribution shift]]"]
models: ["[[Random features model]]"]
review: draft
---

Let the training and test inputs be [[Gaussian covariates with a training and a test covariance|Gaussian with covariances of]] [[equal scale of the training and the test covariances|equal average eigenvalue]], and let the labels be [[Isotropic Gaussian target coefficients|linear with isotropic Gaussian coefficients and Gaussian noise]]. Let the model be the [[Random features model (definition)|random features model]] with [[Gaussian first-layer weights]], fitted by the [[exact minimizer of the training objective]] of its ridge objective with a fixed penalty, in [[proportional asymptotics]], with an activation that is differentiable almost everywhere and bounded, as is its derivative, by an exponential.

Take two test covariances $\Sigma_1$ and $\Sigma_2$ for the same training covariance. If the shift given by $\Sigma_1$ is [[Easier and harder covariate shifts|easier]] than the one given by $\Sigma_2$, then the squared bias $\mathcal{B}$ of the limiting risk is no larger on $\Sigma_1$ than on $\Sigma_2$,

$$\mathcal{B}_{\Sigma_1} \le \mathcal{B}_{\Sigma_2} ,$$

and, if the variance $\sigma^2$ of the label noise is at most $\omega$, the limiting [[risk under a covariate shift|test risk]] $R$ is no larger on $\Sigma_1$ than on $\Sigma_2$,

$$R_{\Sigma_1} \le R_{\Sigma_2} .$$

```quote
Consider two LJSDs satisfying Assump. 4 such that $\mu_{1}\leq\mu_{2}$. Then, in the setting of Thm. 5.3, $B_{\mu_{1}}\leq B_{\mu_{2}}$ and, if $\sigma_{\varepsilon}^{2}\leq\omega$, $E_{\mu_{1}}\leq E_{\mu_{2}}$.
```

> [!notation]
> - $s$ — the common average eigenvalue of the training and test covariances, $s = \operatorname{tr}\Sigma/d$.
> - $\nu$ — the variance of the activation at a Gaussian argument of variance $s$.
> - $\rho$ — the squared linear part of the activation, $\rho = \left( \mathbb{E}[z\varphi(z)]/s \right)^2$ for $z \sim \mathcal{N}(0, s)$.
> - $\zeta$ — the product $s\rho$.
> - $z$ — a standard normal random variable scaled to variance $s$.
> - $\omega$ — the constant $s(\nu/\zeta - 1)$ of the activation, which is the threshold that the label noise has to stay below.
> - $\Sigma_1$, $\Sigma_2$ — two test covariances for the same training covariance.

## Proof

In the source, Section 5.2. Theorem 5.3 gives the limiting bias and variance as functionals of the two joint spectral distributions, and Proposition 5.7 compares those functionals with the Harris inequality; Corollary 5.8 is Proposition 5.7 under the equal scale of Assumption 4, which makes its conditions on the activation constants automatic.

## Remarks

- The order of [[Easier and harder covariate shifts]] is a sufficient condition. Shifts that it does not compare can be ordered one way by one model and the other way by another, as Section 7.1 of the source shows.
- The variance need not be ordered by the same order: an easier shift can have a larger variance, and the condition $\sigma^2 \le \omega$ is what keeps the total error of the easier shift below that of the harder one (Section 7.2).
- The scale of the two covariances is held equal. Without it, the bias depends on the mismatch of scales as well, and the source's conditions for the order of the test error become conditions on the constants of the activation.
- The statement is about Gaussian covariates, a linear target and random features with a fixed first layer. It is not a statement about deep networks, and the source presents it as an explanation of behaviour observed in them.
- The source writes the input dimension as `n_0`, the sample size as `m`, the number of features as `n_1`, the ratios as `φ = n_0/m` and `ψ = n_0/n_1`, the activation as `σ`, and the test covariance as `Σ*`.