---
type: assumption
summary: For every training example, the context tokens of that example are linearly independent.
axis: data
source: "[[mahdavi2024memorization]]"
locator: "Assumption 2"
review: draft
---

For each training example, the matrix whose rows are the context tokens of that example has rank equal to the number of context tokens; that is, the context tokens of each example are linearly independent.

```quote
For each example $t\in[T]$, the context matrix $\bm{E}^{(t)}\in\mathbb{R}^{n\times d}$ has rank $n$.
```

> [!notation]
> - $T$ — the length of an input sequence: the context length of one input example; the source writes it `n`.

## Remarks

- The source writes `n` for the context length and `T` for the number of training examples; this wiki writes $T$ for the context length and $n$ for the number of examples. The source's context matrix has one row per context token of one example and has rank equal to the context length.
- The source motivates the condition with positional encodings: sinusoidal positional encodings are full rank, so the context matrix is full rank when they are added to token embeddings (Section 4.4).
