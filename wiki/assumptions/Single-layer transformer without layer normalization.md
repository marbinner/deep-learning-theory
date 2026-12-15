---
type: assumption
summary: "The model is a single-layer transformer with a feed-forward block, no layer normalization and no residual connections outside the feed-forward network, reading a sequence of tokens to one output vector."
axis: architecture
source: "[[yu2025effect]]"
locator: "Section 3, the model paragraph before Equation 2"
review: draft
---

The model is a single-layer transformer based on the standard architecture, with two modifications for analytical simplicity: layer normalization is omitted — the authors conjecture their key lower bound survives it but do not prove it — and residual connections outside the feed-forward network are excluded, which in the single-layer sequence-to-vector setting does not alter the expressive power because the residual branch can be merged into the feed-forward transformation by reparameterization. The layer has $h$ heads, as [[Multi-head attention]] declares it, of per-head embedding dimension $E$, and is followed by a feed-forward block; the output is read from a designated classification token.

```quote
We consider a single-layer transformer based on the standard architecture (vaswani2017.AttentionAllYou), with two modifications introduced for analytical simplicity. Firstly, we omit layer normalization to simplify the analysis, while acknowledging its practical importance, and we conjecture that our key lower bound (Theorem 2 (2)) still holds when layer normalization is present. Secondly, we exclude residual connections outside the feed-forward network.
```

> [!notation]
> - $E$ — the embedding dimension per head; the source writes it `n`, which this wiki gives to the number of training examples. The total embedding dimension is $Eh$.
> - $D$ — the intrinsic dimension of the target, the number of retrieval minima it asks for; the source writes it `D`.

## Remarks

- The condition restricts the architecture alone. The target class is restricted separately, by the generalized $D$-retrieval tasks of [[yu2025effect]], where $D$ is the number of retrieval minima the target asks for, whose density is their Theorem 1.
- The absence of layer normalization is the main gap to practice: the authors state the conjecture that the lower bound of their Theorem 2 (2) holds with it, and the experiments of their Section 6.1 run without it.
- This is the model of the approximation-rate results of [[yu2025effect]]; it has a feed-forward block, unlike the attention-only models of [[rajaraman2026head]] and [[viswanathan2026formally]], and it approximates to a tolerance rather than computing exactly.
