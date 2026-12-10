---
type: result
summary: For a deep linear network trained on the squared loss, every local minimum of the training objective is a global minimum, under full-rank data and distinct target covariance eigenvalues.
rigor: proved
kind: theorem
provenance: published
source: "[[kawaguchi2016deep]]"
locator: "Theorem 2.3"
assumes: ["[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Full-rank inputs and target with distinct covariance eigenvalues]]"]
independent-of: [initialization, algorithm, regime]
models: ["[[Deep linear network]]"]
excludes: ["[[Spurious local minimum]]"]
review: draft
---

Let the model be a [[Deep linear network (definition)|deep linear network]] of any depth $L \ge 2$ and any layer widths, trained on the [[Squared loss|squared loss]], with training data that satisfy [[Full-rank inputs and target with distinct covariance eigenvalues|the full-rank and distinct-eigenvalue condition]]. Then every local minimum of the training objective is a global minimum.

```quote
Assume that $XX^{T}$ and $XY^{T}$ are of full rank with $d_{y}\leq d_{x}$ and $\Sigma$ has $d_{y}$ distinct eigenvalues. Then, for any depth $H\geq 1$ and for any layer widths and any input-output dimensions $d_{y},d_{H},d_{H-1},\dotsc,d_{1},d_{x}\geq 1$ (the widths can arbitrarily differ from each other and from $d_{y}$ and $d_{x}$), the loss function $\mathcal{\bar{L}}(W)$ has the following properties:

- (i)

It is non-convex and non-concave.

- (ii)

Every local minimum is a global minimum.
```

## Proof

In the source, Appendix B.1. The proof is a case analysis on the rank of the product of the hidden weight matrices. At a critical point the first-order condition and the necessary conditions for a positive semidefinite Hessian imply that either the residual is orthogonal to the inputs, or the composite map is the least-squares regression matrix projected onto the subspace of the leading eigenvectors of the target covariance, at the rank of the smallest hidden width. In the first case the fit is a global minimum of the convex least-squares problem; in the second it is that projected least-squares fit, also a global minimum. When the rank is below the smallest hidden width, the source perturbs the weights without changing the loss until the rank condition holds, so a point that was a local minimum remains one.

## Remarks

- The theorem also states that the loss is non-convex and non-concave, that every critical point which is not a global minimum is a saddle point, and that when the product of the hidden weight matrices has full rank, at the smallest width, the Hessian at every saddle has a negative eigenvalue (parts (i), (iii) and (iv)). The source's Corollary 2.4 adds that in a network with one hidden layer, which the source calls a three-layer network, every saddle point has at least one strictly negative eigenvalue, while in a network with at least two hidden layers there are saddle points whose Hessian has no negative eigenvalue; the statement here records the part about local minima.
- The source writes the number of hidden layers as `H`; this wiki writes the depth as $L$, counting the output layer, so the source's $H$ is $L - 1$ here. The theorem holds for every depth $L \ge 2$ and every width, so the note lists [[Deep linear network (definition)|the architecture]] and not a condition on the regime.
- The assumptions are on the training set: the input Gram matrix and the input-output cross-covariance have full rank, $c \le d$, and the target covariance has $c$ distinct eigenvalues. The source says they are easy to satisfy in practice (Section 2.3).
- The theorem is about the loss surface and not about an algorithm: it does not say that gradient descent reaches a global minimum, and it does not bound the time to escape a saddle. The source's Corollary 3.2 obtains the same four statements for a deep nonlinear ReLU network under the assumption that its activation patterns are Bernoulli variables with a common probability and are independent of the inputs and the weights, which reduces the expected loss to the linear one.