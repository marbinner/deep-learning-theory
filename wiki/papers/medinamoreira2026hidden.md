---
type: paper
title: "The hidden advantage of mask resampling: a theory of masked autoencoders"
authors:
  - "Jorge Medina Moreira"
  - "Lorenzo Bardone"
  - "Lenka Zdeborová"
year: 2026
venue: "arXiv preprint"
arxiv: "2610.01578"
summary: "Analyzes a high-dimensional masked autoencoder with a shared spike and heteroscedastic noise, proves masked linear reconstruction recovers the direction where PCA fails, and predicts mask resampling lowers the sample threshold."
review: draft
---

## What it shows

- Introduces a high-dimensional model of $n$ samples in $d$ coordinates with a rank-one shared latent direction, per-coordinate nuisance variances drawn once from a distribution with mean one and finite second moment, and independent Gaussian noise (Section 2, Eq. (1)).
- Studies a tied single-unit autoencoder with linear or nonlinear activation, trained on masked coordinates and averaged over masks, and, for linear activation, shows that unmasked reconstruction rewards total variance while masked prediction rewards off-diagonal cross-correlations between coordinates (Section 3, Eq. (6)).
- Proves that under heterogeneous coordinate noise, linear dynamic masked reconstruction at linear sample complexity recovers the latent direction with positive alignment for every global minimizer above a sufficient size, while PCA alignment vanishes in probability at every fixed positive sample-to-dimension ratio under bounded-noise conditions or unbounded variance support (Theorem 3.1, Section 3).
- Derives through replica analysis a weak-signal recovery threshold that decreases with the number of masks per sample and is smallest at balanced masking ratio one half, with a leading inverse-mask excess term (Eq. (7), Section 4 and Appendix D).
- Reports experiments on CIFAR-10 with CNN autoencoders, ImageNet-100 with ViT-Base, and a BERT-Medium pilot on GLUE: without stochastic cropping or flipping, dynamic mask resampling improves downstream accuracy over static masking, and BERT mean development scores order dynamic over ten masks over one mask on seven of the eight GLUE tasks (Section 5, Table 1 and Appendix H).
- Reports that adding random cropping and flipping narrows the static–dynamic gap in ViT by improving static masking, and that finite mask collections interpolate between static and dynamic masking on a fixed dataset (Section 5, Figures 4 and 5).

## Limits

- The rigorous recovery theorem is for linear activation, exact averaging over masks and a single latent spike with diagonal heteroscedastic noise; the finite-$K$ and activation comparisons rely on replica calculations rather than proofs.
- The BERT experiment is described as a pilot with one model size and a single fixed data shard; the vision experiments use specific small-scale or reduced datasets and architectures.
