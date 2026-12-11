---
type: result
summary: The reverse pass reads the values that the forward pass computed instead of computing them again, and its storage grows in the worst case in proportion to the number of operations of the function.
rigor: proved
kind: proposition
provenance: published
source: "[[baydin2018automatic]]"
locator: "Section 3.2"
about: ["[[Backpropagation]]"]
assumes: ["[[Objective is a composition of differentiable elementary operations]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
review: draft
---

The derivative of an operation at a node of the graph is a function of the values of its parents, so a reverse pass needs those values, which the forward pass has already computed. An implementation that keeps them evaluates no derivative twice and needs storage for the values of the nodes, which grows in the worst case in proportion to the number of operations of the function that is differentiated. An implementation that keeps fewer of them recomputes the rest, which spends time in place of memory.

```quote
The advantages of reverse mode AD, however, come with the cost of increased storage requirements growing (in the worst case) in proportion to the number of operations in the evaluated function. It is an active area of research to improve storage requirements in implementations by using advanced methods such as checkpointing strategies and data-flow analysis (Dauvergne and Hascoët, 2006; Siskind and Pearlmutter, 2017).
```

## Proof

The source states the storage cost in Section 3.2. The count follows from the backward pass: each edge of the graph is visited once and its derivative is evaluated at the values of the two nodes it joins, so every value that a derivative reads has to be available when the pass reaches the edge; if all of them are kept, the storage is the number of values of the graph, which is the number of operations of the function. A value that is not kept is recomputed from the values before it, which is why an implementation can trade the one for the other.

## Remarks

- The bound is on the worst case and on the graph, not on an implementation: what a framework keeps is a choice it makes, and the choice can be changed for a single layer.
- The memory is the price of the single pass: the forward mode needs no storage of intermediate values but one pass for each coordinate of the gradient, as [[Reverse-mode differentiation computes a gradient at a constant multiple of the cost of the function]] states.
- For a multilayer perceptron the values that are kept are the activations of the hidden layers, so the storage is spent on one array per layer, as wide as the layer and as long as the batch.
