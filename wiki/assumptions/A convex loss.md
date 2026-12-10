---
type: assumption
summary: The loss on one example is a convex function of the prediction.
axis: objective
source: "[[venturi2019spurious]]"
locator: "Theorem 8"
review: draft
---

The loss on one example is convex in its first argument. The [[Squared loss|squared loss]] $(\hat y - y)^2$ is one such loss, and the cross-entropy loss on a one-hot label is another.

```quote
For any continuous activation function $\sigma$ and r.v. ${\mathbf{X}}\in\mathcal{R}_{2}(\sigma,n)$ with finite upper intrinsic dimension $\mathrm{dim}^{*}(\sigma,{\mathbf{X}})<\infty$, the loss function [...] for one-hidden-layer NNs ${\boldsymbol{\Phi}}({\mathbf{x}};{\boldsymbol{\theta}})={\mathbf{U}}\sigma({\mathbf{W}}{\mathbf{x}})$ admits no spurious valleys in the over-parame- trised regime $p\geq\mathrm{dim}^{*}(\sigma,{\mathbf{X}})$.
```

## Remarks

- The source states the condition inside the statement of its Theorem 8 rather than as a named assumption; the quote is the passage in which the source states that it takes the loss convex, and the loss function displayed in the theorem is the expectation of the loss over the data distribution.
- Convexity is what the proof uses to move the output layer along a straight line to a global minimum without raising the loss; the source says of its positive results that they "rely on being able to reduce the network to the case when (convex) optimization over the output layer is sufficient" (Section 6).
