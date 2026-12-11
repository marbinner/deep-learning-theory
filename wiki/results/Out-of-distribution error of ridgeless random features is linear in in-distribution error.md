---
type: result
summary: In ridgeless overparameterized random feature regression, the test risk on one shifted distribution is an affine function of the risk on another as the number of features varies, with a slope that is at least one when the shift is harder.
rigor: proved
kind: proposition
provenance: published
source: "[[tripuraneni2021covariate]]"
locator: "Prop. 5.13 and Remark 5.14"
assumes: ["[[Gaussian covariates with a training and a test covariance]]", "[[Equal scale of the training and the test covariances]]", "[[Isotropic Gaussian target coefficients]]", "[[Random features model (definition)]]", "[[Gaussian first-layer weights]]", "[[Exact minimizer of the training objective]]", "[[No explicit regularization]]", "[[More parameters than samples]]", "[[Proportional asymptotics]]"]
quantity: ["[[Risk under a covariate shift]]"]
about: ["[[Distribution shift]]"]
models: ["[[Random features model]]"]
review: draft
---

Let the training and test inputs be [[Gaussian covariates with a training and a test covariance|Gaussian with covariances of]] [[equal scale of the training and the test covariances|equal average eigenvalue]], let the labels be [[Isotropic Gaussian target coefficients|linear with isotropic Gaussian coefficients and Gaussian noise]], and let the model be the [[Random features model (definition)|random features model]] with [[Gaussian first-layer weights]]. Let the coefficients be the [[exact minimizer of the training objective]] with [[No explicit regularization|no ridge penalty]], so that they are the least-squares fit of minimum norm, in [[proportional asymptotics]] with [[more parameters than samples|more features than samples]], with an activation that is differentiable almost everywhere and bounded, as is its derivative, by an exponential.

Take two test covariances $\Sigma_1$ and $\Sigma_2$ for the same training covariance, and let $R_1$ and $R_2$ be the limiting [[risk under a covariate shift|test risks]] on them. As the number of features varies with the sample size and the input dimension in fixed proportion, the pair $(R_1, R_2)$ lies on a line

$$R_2 = R_0 + c \, R_1 ,$$

where $R_0$ and $c \ge 0$ do not depend on the number of features per sample. If the shift given by $\Sigma_1$ is [[Easier and harder covariate shifts|easier]] than the one given by $\Sigma_2$, then $c \ge 1$; if $\Sigma_2$ is the easier of the two, then $c \le 1$.

```quote
Consider two LJSDs $\mu_{1}$ and $\mu_{2}$. In the setting of Cor. 5.4 and in the overparameterized regime (i.e. $\psi<\phi$), $E_{\mu_{2}}$ is linear in $E_{\mu_{1}}$, parametrically in $\phi/\psi$: [...] where $E_{0}$ and $\textsc{slope}\geq 0$ are constants independent of the overparameterization ratio $\phi/\psi$. Moreover, if $\mu_{1}\leq\mu_{2}$ and $1\leq\zeta_{2}/\zeta_{1}\leq\eta_{2}/\eta_{1}$, then $\textsc{slope}\geq 1$. [...] Moreover, $\textsc{slope}\geq 1$ when $\mu$ is hard and $\textsc{slope}\leq 1$ when $\mu$ is easy.
```

> [!notation]
> - $c$ — the slope of the line that joins the two risks as the number of features varies.
> - $R_0$ — the intercept of that line.
> - $\Sigma_1$, $\Sigma_2$ — two test covariances for the same training covariance.

## Proof

In the source, Proposition 5.13, proved again in Appendix G. In the ridgeless limit the two limiting risks share the factor $1/(m/n - 1)$, which carries the only dependence on the overparameterization ratio: the self-consistent equation that fixes the remaining constants does not involve it. Eliminating that factor gives the line. The bound on the slope for a harder shift is proved from the order on the shifts in Appendix E.

## Remarks

- The line is traced by the model size: each point of it is the pair of risks of one number of features, with the sample size and the input dimension held in proportion. It is a statement about models of different sizes on two fixed test distributions, not about one model trained twice.
- The slope being at least one for a harder shift is the prediction that every point of accuracy gained on the unshifted distribution comes with more than one point on the harder one. Section 5.4 of the source compares this with two shifted ImageNet test sets reproduced from the studies it cites, where the slope is above one for the harder shift and below one for the easier shift (Figure 2b).
- The linearity is exact only in the ridgeless limit. With a ridge penalty it holds approximately, and with fewer features than samples it is clearly violated (Section 7.4 of the source).
- The source writes the two joint spectral distributions as `μ_1`, `μ_2`, the risks as `E_{μ_1}`, `E_{μ_2}`, the ratios as `φ = n_0/m` and `ψ = n_0/n_1`, and the slope as `slope`.