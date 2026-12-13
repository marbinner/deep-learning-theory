---
type: definition
kind: object
summary: A causal transformer that runs at every input length with one set of finite-precision parameters, whose attention logits may add a function of the two positions.
source: "[[huang2025formal]]"
locator: "Definitions 2 and 3"
review: draft
---

A **Limit Transformer** is a causal transformer, with the computation of a causal transformer with absolute positional encodings, that differs from one in three ways:

1. Its context is unbounded: it has a positional encoding for every position, and runs on inputs of every length.
2. All its parameters, the positional encodings included, are written at a fixed finite precision.
3. In every head of every layer, the attention logit between a query position and a key position is the usual bilinear form of their activations plus a term that is a function of the two positions alone.

It satisfies **Periodic** if its positional encodings repeat with some period. It satisfies **Local** if each added positional term is translation-invariant, the same for two pairs of positions that differ by a common shift, and vanishes when the query is more than a fixed distance after the key.

```quote
A Limit Transformer is a transformer $T$ where: [...] All parameters (including positional encodings ${\bm{p}}_{i}$, and the output of $\phi_{l,h}$) are expressed in $p$-bit precision, for some $p\in\mathbb{N}$ [...] Attention logits on input length $N$ are computed as
```

## Remarks

- A single ordinary transformer can tell apart only a bounded number of positions, since its positional encodings have bounded width. The Limit Transformer is the object that the source obtains as the limit of a sequence of transformers whose context, and possibly width, grows. Its parameters are read off from products of parameter vectors through parameter matrices, whose number does not depend on the width (its Section 3.1).
- Periodic and Local make the parameters that concern positions finite in number, so that a bounded regularizer leaves only finitely many Limit Transformers (its Section 3.3).
- The source writes the added positional term as `φ_{l,h}(j, i)` and the positional encodings as `p_i`.
