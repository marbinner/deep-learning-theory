---
type: definition
kind: object
axis: [data, target]
summary: A task whose answer is computed from the input by a known algorithm, represented as the algorithm's computation graph, whose depth and width measure the task's complexity.
source: "[[dziri2023faith]]"
locator: "Section 2.1 and Section 2.2"
review: draft
---

A **multi-step compositional task** is a task whose instances are pairs of an input and an answer, where the answer is computed from the input by a deterministic algorithm, and the task is represented by the algorithm's static computation graph. The nodes of the graph are the values that the algorithm computes and the edges say which values each step reads; the source nodes are the input and the leaf is the answer. The *reasoning depth* of an instance is the length of the longest path from a source node to a node, and its *reasoning width* is the mode of the shortest distance of a node from a source; both are measures of the instance's complexity. An instance is presented to a model as a linearization of its graph, and the task fixes the data (the instances) and the target (the algorithm that produces the answers) together.

```quote
Let $A$ be a deterministic algorithm (function), and let $\mathcal{F}_{A}$ be a set of primitives (functions) the algorithm uses in its execution. Assuming the inputs $\mathbf{x}$ to algorithm $A$ are given, we define $A(\mathbf{x})$’s static computation graph $G_{A(\mathbf{x})}$. $G_{A(\mathbf{x})}\,=\,(V,\,E,\,s,\,op)$ is a directed acyclic graph.
```

## Remarks

- The source instantiates the definition three times: multi-digit multiplication, solved by long-form multiplication; Einstein's logic-grid puzzle, solved by an elimination rule; and a dynamic-programming problem, solved by a linear-time recursion (Section 2.4).
- The source's splits hold out instances whose graphs are deeper or wider than those in training, so the test distribution differs from the training distribution in the complexity of the computation (Section 3.1).
- The definition is not the same as [[Algorithmic reasoning tasks]], which fixes a training length and tests above it: here the split is by the structure of the computation, not by the length of the input alone.
