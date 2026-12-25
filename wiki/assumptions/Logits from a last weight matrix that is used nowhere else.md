---
type: assumption
summary: "The network ends in a trained weight matrix applied to features of any kind, and no other part of the network uses this matrix."
axis: architecture
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-25"
about: ["[[Calibration]]"]
review: draft
---

The network computes $U\,h(x;\vartheta)$ with a trained matrix $U$. The features $h$ can be those of any architecture, trained or fixed, and their parameters $\vartheta$ do not include $U$.

> [!notation]
> - $U$ — the weight matrix of the last layer.
> - $h$ — the features: what the network feeds to its last layer.
> - $\vartheta$ — the parameters of the features.

## Remarks

- Most classifiers and most language models are of this kind. An [[Input embedding tied to the output classifier|embedding that is tied to the output matrix]] is the exception, because the features then depend on $U$ too.
- A bias in the last layer can be written as one more column of $U$, with a feature that is constant one.
