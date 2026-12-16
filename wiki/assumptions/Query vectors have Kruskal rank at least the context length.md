---
type: assumption
summary: Every subset of query vectors of size equal to the context length is linearly independent.
axis: data
source: "[[mahdavi2024memorization]]"
locator: "Assumption 1"
review: draft
---

The query vectors of the training examples have [[Kruskal rank]] at least the context length: every subset of query vectors of size equal to the context length is linearly independent.

```quote
The set of all query vectors $\{{\bm{e}}^{(t)}|{\bm{e}}^{(t)}\in\mathbb{R}^{d}\}_{t=1}^{T}$ has Kruskal Rank at least $n$.
```

> [!notation]
> - $T$ — the length of an input sequence: the context length of one input example; the source writes it `n`.

## Remarks

- The source writes `n` for the context length and `T` for the number of training examples; the wiki writes $T$ for the context length and $n$ for the number of training examples. This note names the context length in words.
- Since the context length is smaller than the embedding dimension in the model of [[mahdavi2024memorization]], this is weaker than requiring the query vectors to be in general position, which would ask for Kruskal rank equal to the embedding dimension.
