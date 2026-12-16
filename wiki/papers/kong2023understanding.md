---
type: paper
title: "Understanding Masked Autoencoders via Hierarchical Latent Variable Models"
authors:
  - "Lingjing Kong"
  - "Martin Q. Ma"
  - "Guangyi Chen"
  - "Eric P. Xing"
  - "Yuejie Chi"
  - "Louis-Philippe Morency"
  - "Kun Zhang"
year: 2023
venue: "2023 IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR)"
arxiv: "2306.04898"
doi: "10.1109/cvpr52729.2023.00765"
summary: "Models data as a hierarchical latent-variable DAG and proves that a masked autoencoder recovers the latent variables shared between masked and visible parts."
review: draft
---

> [!notation]
> - $\mathbf{c}$ — the minimal subset of latent variables that the masked and visible parts share for a given mask.

## What it shows

- Formulates a hierarchical latent-variable data-generating process in which observable pixels have no direct edges among themselves and every variable is generated from its parents by an invertible function plus exogenous noise (Assumption 1, Eq. (1)); the latent graph allows arbitrary DAG structure, with high-level latent variables interpreted as semantic content.
- Proves that each mask determines a unique minimal set $\mathbf{c}$ of latent variables sharing information between the masked and visible parts: both parts are invertible functions of $\mathbf{c}$ and their mask-specific variables, the mask-specific variable of the masked part is independent of the rest, and no smaller set satisfies these properties (Theorem 1).
- Assumes the decoder has non-singular Jacobian almost everywhere, the encoder is a slice of an invertible function, and the two together map their outputs invertibly to the pixels (Assumption 2), then proves that the MAE encoder recovers $\mathbf{c}$ up to a one-to-one mapping (Theorem 2), via a general identifiability theorem for the information-sharing model (Theorem 3).
- Uses the theory to argue that masking ratio and patch size determine which latent level is recovered, that an intermediate masking regime recovers high-level variables, and that both very small and very large ratios lead to low-level representations; validates the predicted dependence on masking ratio and patch size with experiments on ImageNet-1K and its variants.

## Limits

- The theorem is an identifiability result for a population MAE objective whose encoder takes all visible patches and whose decoder sees the mask positions and mask tokens; it is not a statement about optimization or finite-sample convergence.
- Assumption 2 is a strong structural condition on the encoder and decoder: the decoder must be locally invertible almost everywhere and the encoder must be part of an invertible map with the decoder; the proof does not cover an arbitrary trained network.
- The hierarchical DAG with invertible structural functions is a generative model of the data, not a property established for natural images; the paper's experiments test consequences of the model rather than the graph itself.
