---
type: definition
kind: procedure
axis: algorithm
summary: The function of smallest norm in a reproducing kernel Hilbert space that reproduces the training labels.
source: "[[liang2020multiple]]"
locator: "Section 1, Eq. (1)"
review: draft
---

Given training pairs $(x_i, y_i)$ in $\mathbb{R}^d \times \mathbb{R}$, the **minimum-norm kernel interpolant** in the reproducing kernel Hilbert space $\mathcal{H}$ of a kernel $K$ is

$$\hat f \in \arg\min_{f \in \mathcal{H}} \lVert f \rVert_{\mathcal{H}} \quad \text{subject to} \quad f(x_i) = y_i, \quad i = 1, \dots, n .$$

When the kernel matrix $K(X,X)$ is invertible it has the closed form $\hat f(x) = K(x,X)^\top K(X,X)^{-1} y$.

```quote
We investigate the generalization and consistency of minimum-norm interpolants

$\displaystyle\widehat{f}~\in~$
$\displaystyle\underset{f\in\mathcal{H}}{\mathrm{argmin}}\ ~~\left\|f\right\|_{\mathcal{H}}~~~\text{s.t.}~~f(x_{i})=y_{i},~~i=1,\ldots,n$
```

## Remarks

- The source calls the estimator kernel ridgeless regression, because it is the limit of kernel ridge regression as the penalty goes to zero.
- The minimum is taken in the norm of the Hilbert space and not in the Euclidean norm of a coefficient vector; the two coincide for a linear kernel with the Euclidean norm, but not for a general kernel.
