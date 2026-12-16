---
type: paper
title: "A Theoretical Framework for Masked Pretraining (MPT)"
authors:
  - "Qi Zhang"
  - "Runyu Zhou"
  - "Yifei Wang"
  - "Yisen Wang"
year: 2026
venue: "Journal of Machine Learning Research 27(199):1-46, 2026"
arxiv: "2609.06460"
summary: "Extends mask-graph alignment to reconstruction and cross-entropy masked pretraining, gives downstream guarantees, and analyzes the mask-ratio trade-off in a patch model."
review: draft
---

## What it shows

- Formalizes masked pretraining (MPT) with a mask graph between visible and masked views, an induced augmentation graph on visible views, and both pixel-reconstruction losses (MAE, SimMIM) and cross-entropy token prediction losses (BERT, BEiT) (Section 3).
- Under Assumption 1, the existence of a best pseudo-inverse encoder with small autoencoding error for each decoder, proves that the reconstruction loss is lower bounded by an asymmetric mask-graph alignment loss (Theorem 2), then by the symmetric mask-induced alignment loss (Theorems 3 and 4), and under a bi-Lipschitz decoder by the encoder-space alignment loss (Corollary 5); gives the analogous token-level alignment reading for cross-entropy losses (Section 4.2).
- Shows that MPT cannot be minimized by a fully collapsed encoder (Theorem 6) but constructs a dataset on which perfect masked reconstruction is compatible with rank-one representations (Proposition 7), reports dimensional collapse on ImageNet-100, and proposes U-MPT with a uniformity regularizer (Eq. (15)–(16)), which improves linear evaluation, fine-tuning and distribution-shift results on CIFAR-10, ImageNet-100 and ImageNet-1K.
- Under Assumption 1 and a bi-Lipschitz decoder, bounds the downstream classification error of U-MPT by its pretraining loss plus a mask-induced label error (Theorem 9), gives a common lower bound in terms of residual eigenvalues of the augmentation graph (Theorem 10), and analyzes a two-class patch model in which increasing the mask ratio raises the label error, lowers the residual eigenvalues, and makes the downstream bound decrease then increase with an optimum for mask ratio between one half and one (Theorem 11).
- Proposes a patch re-weighting scheme motivated by the bound and reports improved accuracy and distribution-shift robustness (Section 7).

## Limits

- The downstream guarantee is an upper bound for the mean classifier (and its ensemble over views) in terms of population pretraining loss, autoencoding error and label error; the constants and the autoencoding error are not estimated for trained networks.
- The mask-ratio tradeoff of Theorem 11 is proved for a stylized two-class patch model with shared patches, for mask ratios from one half to one and a small shared-patch fraction per position; transfer to natural images is supported by experiments and a surrogate metric, not by the theorem.
- The paper notes that a preliminary version of the alignment analysis appeared at NeurIPS 2022 (Zhang et al., 2022a); the identities overlap with [[zhang2022how]] while the cross-entropy analysis, additional experiments and the toy mask-ratio theorem are new.
