---
type: assumption
summary: The dimension of the tokens grows without bound while the number of tokens, the number of attention heads or matrices and the strength of the signal stay fixed.
axis: regime
source: "[[sagitova2026specialization]]"
locator: "Section III"
review: draft
---

The token dimension $d$ tends to infinity. The length of the sequences, the number of attention heads (or of attention matrices) and every other number that describes the task, such as the number of hidden directions and the strength of the signal, stay fixed.

```quote
We consider the limit of large embedding dimension $D\to\infty$ and constant sequence length, number of spikes, number of heads, signal strength, and initialization
```

## Remarks

- The regime says nothing about the number of samples or steps. A result about training names them in its statement.
- [[xu2026highdimensional]] works in the same regime with a fixed number of attention matrices, whose rank may grow with $d$ (Section 2).
