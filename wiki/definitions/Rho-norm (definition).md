---
type: definition
kind: quantity
summary: A weighted l1 norm of the gradient whose weight in each coordinate is twice the success probability of its sign minus one.
source: "[[safaryan2021stochastic]]"
locator: "Definition 1"
review: draft
---

Let $\rho_i(\theta)$ be the success probabilities of the signs of the stochastic gradient at $\theta$, as in [[Success probability of the sign of the stochastic gradient]]. The **$\rho$-norm** of the gradient is

$$\lVert \nabla_\theta \mathcal{L}(\theta) \rVert_{\rho} := \sum_{i=1}^{p} \bigl( 2\rho_i(\theta) - 1 \bigr) \bigl| \nabla_\theta \mathcal{L}(\theta)_i \bigr| .$$

Under the success-probability bound each weight is positive, so the quantity is a weighted $\ell_1$ norm of the gradient: it vanishes only where the gradient vanishes. The weight is one when a sign is always correct and goes to zero as the success probability approaches one half, so the norm measures the gradient in the geometry that the sign estimates induce.

```quote
#### Definition 1 ($\rho$-norm) .

Let $\rho\coloneqq\{\rho_{i}(x)\}_{i=1}^{d}$ be the collection of probability functions from the SPB assumption. We define the $\rho$-norm of gradient $g(x)$ via

$$\|g(x)\|_{\rho}\coloneqq\sum_{i=1}^{d}(2\rho_{i}(x)-1)|g_{i}(x)|.$$
```

## Remarks

- The source writes the gradient as `g(x)` and the dimension as $d$; this note writes $\nabla_\theta \mathcal{L}(\theta)$ and $p$ parameters, as the [[Notation]] does.
- The quantity is not a norm in the classical sense: it need not satisfy the triangle inequality. It is positive definite under the success-probability bound, and the source notes that it is a mixture of the $\ell_1$ and squared $\ell_2$ norms when the gradient noise is unimodal and symmetric (Eq. (6)).
- A convergence rate stated in this norm depends on the success probabilities through the weights, and the source uses that to say that sign descent has no single geometry attached to it (Section 5.1).
