---
type: assumption
summary: The training objective is the average squared Euclidean reconstruction error over the feature vector, with all features given equal weight.
axis: objective
source: "[[guo2026emergent]]"
locator: "Section 2, Eq. (2)"
review: draft
---

Training minimizes the expected squared Euclidean distance between the input feature vector and the reconstruction, averaged over the features with equal weight. Unlike the importance-weighted objective of some earlier toy models, every feature has the same loss weight.

```quote
$$\mathcal{L}\equiv{1\over n}\mathbb{E}_{\bm{x}}\|\bm{y}-\bm{x}\|^{2}.$$
[...] Unlike Elhage et al. (2022), we assign equal importance to all features.
```


## Remarks

The source writes the number of features as `n`; in this wiki's notation that is the input dimension $d$. The source studies a population objective; on finite data the expectation is replaced by an average over training examples.
