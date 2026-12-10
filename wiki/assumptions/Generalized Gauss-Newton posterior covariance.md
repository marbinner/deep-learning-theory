---
type: assumption
summary: The posterior of the parameters is the Gaussian centred at the maximum a posteriori parameters whose covariance is the inverse of the generalized Gauss-Newton matrix of the training objective there.
axis: algorithm
source: "[[daxberger2021laplace]]"
locator: "Section 2, Four Components"
assumes: ["[[Maximum a posteriori estimate]]"]
uses: ["[[Laplace approximation]]"]
review: draft
---

The network has $L$ layers and $p$ parameters $\theta$, and its training objective is the penalty $r(\theta)$ plus the sum of the loss $\ell$ on each of the $n$ examples, at the [[maximum a posteriori estimate]] $\hat\theta$. The **generalized Gauss-Newton approximation** to the Hessian of the training objective at $\hat\theta$ is

$$G = \sum_{i=1}^{n} J(x_i) \, \nabla^2_f \log \mathbb{P}(y_i \mid f) \big|_{f = f(x_i; \hat\theta)} \, J(x_i)^\top , \qquad J(x) = \nabla_\theta f(x; \theta) \big|_{\hat\theta} ,$$

and the posterior is the [[laplace approximation]] $\mathcal{N}(\hat\theta, G^{-1})$. The source uses the generalized Gauss-Newton matrix and the Fisher information interchangeably, as the two are equal for the log likelihoods it considers, and takes both to be positive semi-definite approximations of a Hessian that may be indefinite.

```quote
One advance in second-order optimization that the LA can benefit from are positive semi-definite approximations to the (potentially indefinite) Hessian of the log-likelihoods of NNs in the second term of Eq. 7 [38]. [...] As the Fisher and GGN are equivalent for common log-likelihoods [38], we will henceforth refer to them interchangeably. In deep LAs, they have emerged as the default choice [23, 24, 28, 29, 27, 26, etc.]
```

> [!notation]
> - $J(x)$ — the Jacobian of the output of the network with respect to all its parameters, at the fitted parameters.
> - $G$ — the generalized Gauss-Newton matrix of the training objective at the fitted parameters.
> - $r(\theta)$ — the penalty of the training objective, the negative log prior of the parameters.

## Remarks

- The matrix is positive semi-definite by construction, so its inverse exists whenever it is positive definite, and the posterior has no negative curvature to represent.
- The source calls the generalized Gauss-Newton matrix and the Fisher the default choice in deep Laplace approximations, and notes that both are still quadratically large, so that a factorization such as a diagonal, a Kronecker-factored or a low-rank one is needed for a network of any size.
- Where the approximation is taken over the weights of the output layer alone, [[last-layer laplace approximation]], the Hessian of the posterior coincides with this matrix.