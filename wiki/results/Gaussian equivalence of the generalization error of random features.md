---
type: result
summary: The generalization error of the random features model and that of its Gaussian surrogate converge in probability to the same constant, under the conditions for the training error and one more.
rigor: proved
kind: proposition
provenance: published
source: "[[hu2022universality]]"
locator: "Proposition 1"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Gaussian feature matrix]]", "[[Labels from a single-index teacher]]", "[[Convex loss and strongly convex penalty]]", "[[Odd activation with bounded derivatives]]", "[[Exact minimizer of the training objective]]", "[[Proportional asymptotics]]"]
shows: ["[[Gaussian equivalence (definition)]]"]
models: ["[[Random features model]]"]
frameworks: ["[[High-dimensional asymptotics]]"]
review: draft
---

Take the setting of [[Gaussian equivalence of the training error of random features]], and let the generalization error of each model be the mean squared error of its fitted predictor against the label on a new sample, after a post-processing function of the prediction. The post-processing function is differentiable except at finitely many points, and it and its derivative are bounded by a polynomial. Suppose in addition that the optimal value of the surrogate's perturbed objective, divided by $n$, converges in probability to a limit function of the two perturbations, that this limit has partial derivatives at zero, and that the derivative with respect to the first perturbation is nonzero. Then the generalization errors of the two models converge in probability to the same constant. That constant is an expectation over two independent standard normal variables; it is the same for both models, and the source writes it in terms of the surrogate's limit and the post-processing function.

```quote
Proposition 1 .
Under Assumptions (A.1)–(A.9), we have
$$\mathcal{E}_{\text{gen}}(\boldsymbol{A})\overset{\mathcal{P}}{\longrightarrow}\mathcal{E}_{\text{gen}}^{\ast}\quad\text{and}\quad\mathcal{E}_{\text{gen}}(\boldsymbol{B})\overset{\mathcal{P}}{\longrightarrow}\mathcal{E}_{\text{gen}}^{\ast},$$
where
$$\mathcal{E}_{\text{gen}}^{\ast}\overset{\text{def}}{=}\mathbb{E}\,_{z_{1},z_{2}}\big[\theta_{\text{teach}}(z_{1})-{\theta_{\text{out}}}(\pi^{\ast}z_{1}+[\rho^{\ast}-(\pi^{\ast})^{2}]^{1/2}z_{2})\big]^{2},$$
and $z_{1},z_{2}$ are two independent standard Gaussian random variables.
```

## Proof

In the source, Section II-E. The generalization error is written as a function of the optimal value of a perturbed objective, so that the training-error theorem applies to its derivatives with respect to the perturbations; the extra assumption that the limit exists and that one derivative is nonzero is what lets the two models be compared after the perturbation.

## Remarks

- The extra assumption is the source's Assumption (A.9). It is a condition on the surrogate, not on the data or the model: it says that the optimal value of the surrogate's perturbed objective, divided by $n$, has a limit that is differentiable in the two perturbations, and that the derivative with respect to the first does not vanish. The perturbed objective adds two terms to the training objective, and at zero perturbation its optimal value divided by the number of features is the training error.
- The post-processing function is the source's `\theta_{\text{out}}`, the sign function for a classification task and the identity for a regression task. The source bounds it, together with the teacher, by a polynomial in Assumption (A.7).
- The limit is written in the source with `\rho^{\ast}` and `\pi^{\ast}`, the two derivatives of the limit function at zero, and with `z_1`, `z_2` standard normal. It is not an explicit formula in the parameters of the model until the surrogate's limit is computed, which for ridge regression is the subject of [[The Gaussian covariates model has the same test error as random features]].
