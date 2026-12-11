---
type: assumption
summary: "The gate, increment, output and skip maps of a state space model do not depend on the position in the sequence."
axis: architecture
source: "[[merrill2024illusion]]"
locator: "Theorem 4.2"
review: draft
---

In a [[state space model layer]], the gate, the increment, the output map and the skip map are the same at every position: they do not depend on the input $x_t$ or on the position $t$. The layer is therefore a linear recurrence with fixed coefficients, and the source calls it non-gated. S4 is the instance of this condition among the models the source names.

```quote
Let $M$ be a log-precision generalized linear SSM such that, for any $i$,
[...]
Then there exists an $\mathsf{L}$-uniform $\mathsf{TC}^{0}$ circuit family that computes $M$'s convolutional form.
```

## Remarks

- The source's condition is on the four matrices of Definition 2.1 at once; the note states it for the layer of this wiki, whose gate and increment are the maps that the source writes as matrices.
- This is stronger than time invariance: a time-invariant layer may still have an increment that depends on the input (Section 2.1).
- The source contrasts it with the diagonal condition, which allows the gate to depend on the input but keeps it diagonal (Theorem 4.4).
