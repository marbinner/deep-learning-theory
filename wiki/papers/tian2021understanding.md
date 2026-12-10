---
type: paper
title: "Understanding Self-supervised Learning with Dual Deep Networks"
authors: ["Yuandong Tian", "Lantao Yu", "Xinlei Chen", "Surya Ganguli"]
year: 2021
venue: "arXiv preprint arXiv:2010.00578"
arxiv: "2010.00578"
summary: Each layer of a dual deep ReLU network trained by a contrastive loss is updated by a positive semi-definite covariance operator; in a latent tree model this amplifies lucky nodes into latent-correlated units.
review: draft
---

## What it shows

- For the simple contrastive loss, the update of the weights of every layer in the large-batch limit is by the covariance operator of the augmentation-averaged connection across data points, which is positive semi-definite and time-varying (Theorem 3); for triplet and InfoNCE losses the operator has the same form plus a residue term that is zero for the simple loss (Theorem 4).
- The covariance operator amplifies, at every layer, the variability of the connection across data points that survives averaging over the augmentation distribution; the paper reads this as the mechanism by which SimCLR learns (Section 4).
- Under a hierarchical latent tree model, with augmentation that changes the nuisance latents and preserves the root latent, a linear neuron performs dimensionality reduction onto the augmentation-preserved subspace, and a ReLU neuron with a local receptive field amplifies initial selectivity to object-selective features, which a linear neuron cannot do (Section 5.1).
- With sufficient over-parameterization, at random initialization there are nodes whose activation correlates weakly with a latent variable of the hierarchical model (Theorem 5), and training under a constant Jacobian grows their pre-activation gap proportionally (Section 6.1, Theorem 6 and the update that follows it).
- In experiments on CIFAR-10 and STL-10, a loss constructed to have the covariance operator of Theorem 4 without the residue performs comparably to InfoNCE, which the paper reads as evidence that the covariance operator is the dominant part of the update (Table 2).

## Limits

- The exact covariance-operator result is for the large-batch limit; for the triplet and InfoNCE losses it carries a residue term whose size during training the paper expects to shrink but does not prove.
- The feature-emergence results need a hierarchical latent tree model of the data, an augmentation that changes the nuisance latents and preserves the semantic ones, and over-parameterization; the deep-network analysis assumes a constant Jacobian, which the paper says changes in practice and leaves for future work.
- The experiments are linear evaluations of frozen representations with ResNet-18, repeated five times.