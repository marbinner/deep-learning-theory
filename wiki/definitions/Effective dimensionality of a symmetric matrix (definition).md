---
type: definition
kind: quantity
summary: "The effective dimensionality of the Hessian of a model's loss with respect to a regularization constant: the sum over its eigenvalues of the eigenvalue over eigenvalue plus the constant."
source: "[[maddox2020rethinking]]"
locator: "Definition 2.2, Equation 3"
models: ["[[Linear regression]]"]
review: draft
---

Let $H$ be the Hessian of the loss of a model with $p$ parameters at its current parameters, with eigenvalues $\nu_1 \ge \nu_2 \ge \cdots \ge \nu_p$, and let $z > 0$ be a regularization constant. The **effective dimensionality** of the model is

$$N_z(H) = \sum_{i=1}^{p} \frac{\nu_i}{\nu_i + z} ,$$

the sum over its eigenvalues of the eigenvalue over eigenvalue plus the constant. An eigenvalue much larger than $z$ contributes approximately one and one much smaller than $z$ approximately none, so the quantity counts, softly, the directions of parameter space in which the loss is curved above the scale $z$: the directions the data have determined. The source takes the definition from MacKay 1992a and computes it with an approximate Lanczos eigenspectrum of the Hessian of the loss on the training data, with $z$ set by the prior variance.

```quote
The effective dimensionality of a symmetric matrix $A\in\mathbb{R}^{k\times k}$ is defined as [...] in which $\lambda_{i}$ are the eigenvalues of $A$ and $z>0$ is a regularization constant MacKay (1992a).
```

> [!notation]
> - $\nu_i$ — the $i$-th largest eigenvalue of the covariance $\Sigma$ of the note that uses it, or of the Hessian $H$ where the note is about the Hessian.
> - $A$ — the symmetric matrix of the general definition.
> - $N_z$ — the effective dimensionality of a symmetric matrix with respect to the regularization constant $z$.
> - $z$ — the regularization constant against which the eigenvalues are compared: in the source's Bayesian reading, the inverse prior variance.

## Remarks

- The source writes the eigenvalues as `\lambda_i` and the quantity as `N_{eff}`; this wiki writes the eigenvalues $\nu_i$ and the quantity $N_z$ to keep the constant visible.
- The definition is of a symmetric matrix $A$; applied to the Hessian it estimates how many parameter directions the data have determined. It is not invariant to reparameterization: the source compares only models of the same parameterization ([[maddox2020rethinking]], Section 2.5).
- It differs from the [[Effective rank of a matrix (definition)|effective rank]] of a matrix, the spectral entropy of its singular values, and from the [[Participation ratio (definition)|participation ratio]] of a covariance: all three read the decay of a spectrum, but the entropy weights the small directions logarithmically, the participation ratio quadratically, and $N_z$ with the threshold $z$.
- The source computes the Hessian eigenspectrum with 100 Lanczos steps and notes that the estimate is biased by leaving out the small eigenvalues, which it expects to contribute negligibly (Appendix G).
- [[khachaturov2024complexity]] apply the same quantity of the Hessian on the test data to many commercial classification models and report a near-linear inverse relationship between it and adversarial robustness.