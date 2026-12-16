---
type: assumption
summary: Demonstrations are retrieved from a labelled classification training set, and a small clean subset of that training set is available.
axis: data
source: "[[kang2024incontext]]"
locator: "Section 2 and Section 4"
review: draft
---

A query in a natural-language classification task is answered by retrieving demonstrations from a pre-defined retrieval set built from a labelled training set. A small clean subset of the training set is available for methods that need trusted labels, such as auxiliary classifiers and correction models.

```quote
We assume that the pre-defined retrieval set $\mathcal{D}$ is corrupted by various noise rates $r_{i}\in[0,1]$, yielding noisy retrieval set.
Specifically, we select $r_{i}\times|\mathcal{D}|$ demonstrations and flip each of label $y$ to $\bar{y}\in\{c_{1},...,c_{m}\}-\{y\}$ with uniform transition probability, following the previous study (Natarajan et al., 2013).
As in traditional learning with noisy labels problem (Song et al., 2023; Hendrycks et al., 2018; Kye et al., 2022), we assume that a small size of clean dataset is accessible.
Such a small-sized clean set can be constructed at a relatively low cost and is effective in significantly building a robust model to noisy labels.
We sample a small clean subset $\mathcal{D}^{\prime}$ and use it to make models more robust to label noise.
```

## Remarks

- The source uses a clean subset equal to 10% of the training set and 10 demonstrations per prompt (Section 4). The condition says only that such a subset exists and is clean.
- The corruption of the retrieval set is the separate condition [[Uniform label flipping in a retrieval set]].
