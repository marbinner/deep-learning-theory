---
type: assumption
summary: The weight and activity perturbations of the forward-gradient estimators are independent zero-mean unit-variance Gaussian variables, so their fourth moment is three times the square of their variance.
axis: algorithm
source: "[[ren2023scaling]]"
locator: "Section 3.2 and Appendix 9"
review: draft
---

The perturbations of the weight-perturbed and activity-perturbed forward-gradient estimators are independent, have zero mean and unit variance, and have Gaussian fourth moment: the fourth moment of each perturbation equals three times the square of its variance. The source samples the weight perturbations from a zero-mean unit-variance Gaussian distribution (Section 3.2), and its variance proofs in Appendix 9 use the fourth moment equal to three times the squared variance for both weight and activity perturbations.

```quote
Let $w_{ij}$ be the weight connection between unit $i$ and $j$, and $f$ be the loss function. We can estimate the gradient by sampling a random matrix with iid elements $v_{ij}$ drawn from a zero-mean unit-variance Gaussian distribution. The estimator is
[...]
$\displaystyle\frac{1}{N}\Exp_{x}\left[\nabla w_{ij}^{2}\cdot(\Exp[v_{ij}^{4}]-\Exp_{v}[v_{ij}^{2}]^{2})+\sum_{i^{\prime}j^{\prime}\neq ij}\Var_{v}\left(\nabla w_{i^{\prime}j^{\prime}}v_{ij}v_{i^{\prime}j^{\prime}}\right)\right]$
[...]
$\displaystyle\frac{1}{N}\Exp_{x}\left[\nabla w_{ij}^{2}(3\Var_{v}[v_{ij}]^{2}-\Exp_{v}[v_{ij}^{2}]^{2})+\sum_{i^{\prime}j^{\prime}\neq ij}\nabla w_{i^{\prime}j^{\prime}}^{2}\Var_{v}\left(v_{ij}v_{i^{\prime}j^{\prime}}\right)\right]$
[...]
$\displaystyle\frac{1}{N}\Exp_{x}\left[\nabla w_{ij}^{2}(3\Var_{u}(u_{j})^{2}-\Exp_{u}[u_{j}^{2}]^{2})+\sum_{j^{\prime}\neq j}\nabla w_{j^{\prime}}^{2}\Var_{u}\left(u_{j}u_{j^{\prime}}\right)\right]$
```

## Remarks

The source's variance formulas have coefficients that depend on this fourth moment; under a general independent zero-mean unit-variance perturbation the formulas would involve its fourth moment instead of the constant $3$. The definition of [[Forward gradient]] from [[baydin2022gradients]] only requires independent zero-mean unit-variance entries for unbiasedness; the Gaussian condition is the additional condition used by [[ren2023scaling]] for the explicit variance formulas.
