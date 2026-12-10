---
type: result
summary: In ridgeless overparameterized random feature regression, adding features narrows the difference between the test risk on a harder covariate shift and the risk on an easier one.
rigor: proved
kind: proposition
provenance: published
source: "[[tripuraneni2021covariate]]"
locator: "Prop. 5.12"
assumes: ["[[Gaussian covariates with a training and a test covariance]]", "[[Equal scale of the training and the test covariances]]", "[[Isotropic Gaussian target coefficients]]", "[[Random features model (definition)]]", "[[Gaussian first-layer weights]]", "[[Exact minimizer of the training objective]]", "[[No explicit regularization]]", "[[More parameters than samples]]", "[[Proportional asymptotics]]"]
quantity: ["[[Risk under a covariate shift]]"]
about: ["[[Distribution shift]]"]
models: ["[[Random features model]]"]
review: draft
---

Let the setting be that of [[Out-of-distribution error of ridgeless random features is linear in in-distribution error|the linear relation between the two risks]]: Gaussian inputs with covariances of equal average eigenvalue, a linear target with isotropic Gaussian coefficients, and the [[Random features model (definition)|random features model]] with [[Gaussian first-layer weights]], fitted by the [[exact minimizer of the training objective]] with [[No explicit regularization|no ridge penalty]] in [[proportional asymptotics]] with [[more parameters than samples|more features than samples]], with an activation that is differentiable almost everywhere and bounded, as is its derivative, by an exponential. Take two test covariances $\Sigma_1$ and $\Sigma_2$ for the same training covariance, with the shift given by $\Sigma_1$ [[Easier and harder covariate shifts|easier]] than the one given by $\Sigma_2$, and let $m/n$ be the number of features per sample. The gap between the two limiting [[risk under a covariate shift|test risks]] is a nonincreasing function of $m/n$:

$$R_{\Sigma_2} - R_{\Sigma_1} \text{ is nonincreasing in } \frac{m}{n} .$$

```quote
Consider two LJSDs $\mu_{1}$ and $\mu_{2}$ such that $\mu_{1}\leq\mu_{2}$ and ${1\leq\zeta_{2}/\zeta_{1}\leq\eta_{2}/\eta_{1}}$. Then, in the setting of Cor. 5.4 and in the overparameterized regime (i.e. $\psi<\phi$), the generalization gap $E_{\mu_{2}}-E_{\mu_{1}}$ is a nonincreasing function of the overparameterization ratio $\phi/\psi$.
```

> [!notation]
> - $\Sigma_1$, $\Sigma_2$ — two test covariances for the same training covariance.

## Proof

In the source, Section 5.3, with the proof in Appendix F. Proposition 5.12 is proved directly: in the ridgeless overparameterized regime the source's self-consistent equation does not involve the overparameterization ratio, so neither bias depends on it and the derivative of the gap is the derivative of the difference of the variances alone. Propositions 5.10 and 5.11 are not used. Under the equal scale of Assumption 4 the conditions on the activation constants of Proposition 5.12 are automatically satisfied, which is why they do not appear here.

## Remarks

- The gap is nonnegative when the label noise is at most the threshold that [[A harder covariate shift increases the bias and the test error of random feature regression|the theorem on harder shifts]] sets; without that condition an easier shift can have the larger total error, as Section 7.2 shows, so the statement says that the gap becomes smaller as features are added, not that the harder shift is always worse.
- The source writes the ratios as `φ = n_0/m` and `ψ = n_0/n_1`, so its overparameterization ratio `φ/ψ` is the number of features per sample used here, and writes the risks as `E_{μ_1}` and `E_{μ_2}`.
- The statement is about the limit, in which the number of features, the sample size and the input dimension grow in proportion; it says nothing about the gap at one finite model size.