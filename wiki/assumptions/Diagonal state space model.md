---
type: assumption
summary: "The transition of a state space model is a diagonal matrix whose entries are computed from the input."
axis: architecture
source: "[[merrill2024illusion]]"
locator: "Theorem 4.4"
review: draft
---

In a [[state space model layer]], the gate at every position is a diagonal matrix, so the state update multiplies each coordinate of the previous state by its own entry and adds the increment. The entries of the gate, and the increment, output and skip maps, are computed from the input $x_t$ by maps that a log-space-uniform constant-depth threshold circuit computes. The S6 layer of Mamba is the instance of this condition among the models the source names.

```quote
Let $M$ be a log-precision generalized linear SSM where for $1\leq i\leq n$:
[...]
the transition matrix $\bar{\mathbf{A}}_{i}$ is diagonal, denoted $\diag(\bar{\mathbf{a}}_{i})$ where $\bar{\mathbf{a}}_{i}\in\mathbb{R}^{d}$;
[...]
Then there exists an $\mathsf{L}$-uniform $\mathsf{TC}^{0}$ circuit family that computes $M$'s convolutional form.
```

## Remarks

- The source proves the same containment when the transitions are simultaneously diagonalizable by one fixed matrix, not only diagonal (Theorem 4.6).
- The condition allows the gate to depend on the input, which the non-gated condition forbids; it is the form that Mamba's selection mechanism takes (Section 4.3).
- A diagonal gate is a vector of entries, so the elementwise product of the layer is the matrix product of the source.
