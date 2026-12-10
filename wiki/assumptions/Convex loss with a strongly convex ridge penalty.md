---
type: assumption
summary: The training loss is convex and differentiable, and the ridge penalty added to it is strongly convex.
axis: objective
source: "[[cornacchia2022learning]]"
locator: "Section 2.1, assumption (A1)"
review: draft
---

The training objective is a sum of two terms: a loss $\mathcal{L}$ over the training sample that is proper, closed, lower semi-continuous, convex, differentiable and pseudo-Lipschitz of order two in both arguments, and a ridge penalty that is strongly convex, differentiable and pseudo-Lipschitz of order two. The minimiser of their sum is then unique.

```quote
the functions $\mathcal{L},r_{\lambda}$ are proper, closed, lower-semicontinuous, convex functions. The loss function $\mathcal{L}$ is differentiable and pseudo-Lipschitz of order 2 in both its arguments. We assume additionally that the regularisation $r_{\lambda}$ is strongly convex, differentiable and pseudo-Lipschitz of order 2
```

## Remarks

- The source states the assumption for its empirical risk minimisation over a matrix of weights, with the ridge penalty $\lambda \lVert W \rVert^2 / 2$, the squared norm of the weight matrix. The cross-entropy and the square loss both satisfy the conditions on the loss, and the paper analyses both.
- Strong convexity of the penalty, not of the loss, is what makes the minimiser unique; the source attributes the success of its approximate message passing argument to the convexity of the problem (Section 2.1), and assumes the solution of the self-consistent equations to be unique (Theorem 2.1).
- Convexity is what makes the problem tractable, and it is not a property of the training loss of a neural network. A result stated under this condition is about a convex empirical risk, and not about a network trained by SGD in practice.
