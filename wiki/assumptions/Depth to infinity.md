---
type: assumption
summary: "The statement is about the limit in which the number of layers, or of smoothing steps, goes to infinity, with the graph and the signal fixed."
axis: regime
source: "[[li2018deeper]]"
locator: "Theorem 1"
review: draft
---

The number of layers, or of applications of the smoothing operator, goes to infinity, with the graph and the signal fixed. A statement under this condition describes the limit of the propagation and says nothing about a finite number of layers.

```quote
If a graph has no bipartite components, then for any $\mathbf{w}\in\mathbb{R}^{n}$, and $\alpha\in(0,1]$, [...] they converge to a linear combination of $\{\mathbf{1}^{(i)}\}_{i=1}^{k}$ and $\{D^{-\frac{1}{2}}\mathbf{1}^{(i)}\}_{i=1}^{k}$ respectively.
```

## Remarks

The condition is about depth and not about the size of the graph, the number of features or the number of samples. It is not the [[Infinite training time]] of an optimization run: no training is involved, and the limit is over the layers of a fixed linear propagation.