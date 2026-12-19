---
type: assumption
summary: "The examples are exchangeable: every ordering of them has the same joint distribution."
axis: data
source: "[[shafer2008tutorial]]"
locator: "Section 3"
title: "Exchangeable examples"
review: draft
---

The examples $z_1, \dots, z_N$ are exchangeable: for every permutation of the indices, the reordered sequence has the same joint probability distribution as the original one.

```quote
Definition of exchangeability using permutations. The variables $z_{1},\dots,z_{N}$ are exchangeable if for every permutation $\tau$ of the integers $1,\dots,N$, the variables $w_{1},\dots,w_{N}$, where $w_{i}=z_{\tau(i)}$, have the same joint probability distribution as $z_{1},\dots,z_{N}$.
```

> [!notation]
> - $z$ — an example: an input together with its label, $(x, y)$, or a value to predict on its own.
> - $N$ — the number of examples in a sequence, of any length.
> - $\tau$ — a permutation of the indices $1, \dots, N$.

## Remarks

- The source writes the examples as `z_1, ..., z_N` and the permutation as `\tau`; this wiki writes the number of examples as $n$ when they are a training sample, and $N$ here because the source states the condition for a sequence of any length.
- [[Independent training examples|Independent examples from the data distribution]] are exchangeable, but the condition is weaker: exchangeable variables can be dependent. The source notes that averaging exchangeable variables keeps them exchangeable but not independent.
- This is the assumption [[shafer2008tutorial]] state for conformal prediction in Section 3; they call it "the basic model for conformal prediction".
