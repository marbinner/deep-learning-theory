---
type: definition
kind: object
summary: A kernel that depends on its two inputs only through a positive semi-definite matrix, the Mahalanobis distance between them.
axis: [architecture, objective]
source: "[[radhakrishnan2022mechanism]]"
locator: "Section 2.2"
review: draft
---

Let $M$ be a symmetric positive semi-definite matrix. A **Mahalanobis kernel** is a kernel of the form $k(x, x'; M) = \rho(\lVert x - x' \rVert_M)$ for a decreasing function $\rho$, where $\lVert x - x' \rVert_M^2 = (x - x')^\top M (x - x')$ is the Mahalanobis distance between $x$ and $x'$ set by $M$. The source uses the Laplace kernel, the exponential of minus a positive bandwidth times the Mahalanobis distance; the parametrized kernel ridge regression of [[beaglehole2024average]] uses kernels of the same form with a profile that is strictly decreasing, strictly positive and $1$ at distance zero, which covers the Gaussian and Laplace kernels.

```quote
Unlike traditional kernel functions that are fixed in advance before training, we use kernel functions that incorporate a learnable feature matrix $M$ into the kernel function. For simplicity, we utilize a generalization of the Laplace kernel given by $K_{M}(x,z)=\exp(-\gamma\|x-z\|_{M})$ where $\gamma>0$, $M$ is a positive semi-definite, symmetric feature matrix, and $\|x-z\|_{M}^{2}:=(x-z)^{T}M(x-z)$ denotes the Mahanolobis distance between data points $x,z$.
```

> [!notation]
> - $M$ — the positive semi-definite matrix that sets the Mahalanobis distance of the kernel. Here $M$ stands for the metric of the kernel, not for a width or a norm.
> - $\rho$ — the profile of the Mahalanobis kernel: the decreasing function of the Mahalanobis distance that the kernel evaluates.

## Remarks

- The matrix $M$ is what makes the kernel learnable: in the [[Recursive feature machine]] it is set at each iteration to the [[Average gradient outer product (definition)|average gradient outer product]] of the fitted predictor, and in the parametrized kernel ridge regression of [[beaglehole2024average]] it is optimized over, which is what makes that regression a search over kernels and not only over coefficients.
- The source notes that Mahalanobis kernels extend to non-radial kernels by $K_M(x, x') = K(M^{1/2} x, M^{1/2} x')$ for a base kernel $K$, and that the statistical literature defines the Mahalanobis distance with $M^{-1}$ where the metric-learning literature, which the source follows, omits the inverse.
- The definition names the architecture and the objective parts of the setup because the kernel is both the function class the regressor ranges over and the penalty it is measured in.