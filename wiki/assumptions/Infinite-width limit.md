---
type: assumption
summary: "The hidden width of the network tends to infinity while the input dimension and the other sizes are held fixed."
axis: regime
source: "[[morwani2023simplicity]]"
locator: "Section 3.3 and Theorem 4.1"
models: ["[[Two-layer network]]"]
review: draft
---

The number of hidden units of the one-hidden-layer network tends to infinity, so that the model is described by a distribution over its parameters in the infinite-width limit.

```quote
For 1-hidden layer neural networks with ReLU activation in the infinite width limit i.e., as $m\rightarrow\infty$
```

## Remarks

The source invokes the infinite-width characterization of rich-regime training by Chizat and Bach and states the result in that limit. The limit is a condition on the size of the network, separate from the initialization and the objective.
