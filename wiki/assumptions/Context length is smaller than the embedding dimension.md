---
type: assumption
summary: The context length of every input example is smaller than the embedding dimension.
axis: regime
source: "[[mahdavi2024memorization]]"
locator: "Theorem 1"
review: draft
---

In the training set of a single-layer multi-head attention layer, the context length $T$ is smaller than the embedding dimension $d$.

```quote
Let $\mathcal{T}=\left\{\left(\bm{E}^{(t)},{\bm{e}}^{(t)},\bm{y}^{(t)}\right)\right\}_{t=1}^{T}$ be a training set with context size $n<d$. [...] The assumption that $n<d$ is general practice.
```

> [!notation]
> - $T$ — the length of an input sequence: the context length of one input example; the source writes it `n`.

## Remarks

- The source writes `n` for the context length and `T` for the number of training examples; this wiki writes $T$ for the context length and $n$ for the number of training examples.
- The source says the assumption is general in practice and gives the context-to-embedding ratios of ViT, BERT and GPT-3 as examples (Section 4, before Section 4.1).
