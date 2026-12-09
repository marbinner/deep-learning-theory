---
type: result
summary: A SimCLR model trained on ImageNet for 100 epochs has a 128-dimensional embedding whose covariance spectrum has a number of singular values that drop to zero, so the embedding vectors occupy a lower-dimensional subspace.
rigor: empirical
provenance: published
source: "[[jing2022dimensional]]"
locator: "Section 3 and Figure 2"
unreported: [initialization]
shows: ["[[Dimensional collapse]]"]
uses: ["[[Embedding covariance]]"]
review: draft
---

A SimCLR model with a two-layer MLP projector, trained on ImageNet for 100 epochs with the standard recipe, has an embedding of dimension $128$ whose covariance has a number of singular values that drop to zero. The embedding vectors of the validation set therefore occupy a lower-dimensional subspace than the space available to them: dimensional collapse.

```quote
We train a SimCLR model (Chen et al. (2020a)) with a two-layer MLP projector. We followed the standard recipe and trained the model on ImageNet for 100 epoch. [...] We observe that a number of singular values collapse to zero, thus representing collapsed dimensions.
```

## Method

The authors train SimCLR (ResNet-50 backbone, two-layer MLP projector, 100 epochs, standard recipe) on ImageNet, collect the $128$-dimensional embedding vectors on the validation set, form the covariance $C$ of those vectors (Equation 1), and plot its singular values in sorted order on a logarithmic scale. A number of singular values drop to zero.

## Remarks

The measurement is on one model and one dataset: it shows that dimensional collapse occurs in contrastive learning, not how often it occurs or how large the collapsed subspace is. The same paper reports the collapse of the representation space of SimCLR without a projector, of dimension $2048$ (Section 6, Figure 7), and attributes the absence of collapse in the embedding space of SimCLR with a projector to the projector. The paper does not measure how the spectrum depends on the augmentation strength or the number of layers; those are varied in its toy models (Figures 3, 6 and 11).