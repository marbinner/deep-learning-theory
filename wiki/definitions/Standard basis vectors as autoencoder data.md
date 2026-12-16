---
type: definition
kind: object
summary: The inputs are the standard basis vectors of the feature space, each paired with itself as its reconstruction target.
axis: [data, target]
source: "[[lecomte2023causes]]"
locator: "Section 2.1"
review: draft
---

The data of the autoencoder are the $N$ standard basis vectors of $\mathbb{R}^N$, each paired with itself: the input-output pairs are a standard basis vector and the same vector. The target of each example is the input vector itself.

```quote
and is trained with the $n$ standard basis vectors as data (so that the “features” are just individual input coordinates): that is, the input/output data pairs are $(e_{i},e_{i})$ for $i\in[n]$, where $e_{i}\in\mathbb{R}^{n}$ is the $i^{\mathrm{th}}$ basis vector.
```

> [!notation]
> - $N$ — the number of features.

## Remarks

The source writes `n` for the number of features and `e_i` for the $i$-th basis vector of $\mathbb{R}^n$; this note writes $N$ for the number of features, as the wiki reserves $n$ for the number of training examples.
