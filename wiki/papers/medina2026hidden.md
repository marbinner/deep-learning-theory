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
summary: "Proves in a spiked model with heterogeneous noise that masked linear reconstruction recovers the latent direction where PCA fails, and predicts benefits of mask resampling."
review: draft
---

## What it shows

- Studies a tied one-hidden-unit autoencoder trained on a number of samples linear in the dimension, from a rank-one latent signal with coordinate-specific noise variances, where hidden coordinates are predicted from visible ones under a fixed collection of masks per sample (Section 2, Eq. (1)–(3)); one mask per sample is static masking and averaging over masks is dynamic masking.
- Shows the population hidden-coordinate objective rewards cross-correlations between different coordinates, while unmasked linear reconstruction rewards total variance and is equivalent to PCA (Section 3, Eq. (5)–(6)).
- Proves under Gaussian latent and spike priors and a mean-one coordinate-variance law supported away from zero with finite second moment that for every sufficiently large finite sample complexity, every global minimizer of the linear dynamic-masking objective has positive squared alignment with the planted direction; if the variance support is unbounded or additional bounded-noise conditions hold, unmasked reconstruction (PCA) has alignment tending to zero for every fixed sample complexity (Theorem 3.1, Assumption E.1).
- Uses the replica method to predict weak recovery thresholds and downstream linear-probe accuracy for linear and nonlinear activations (Sections 4 and C), obtaining a weak-signal threshold formula whose excess sample requirement falls proportionally to $1/K$ with the number $K$ of masks per sample (Eq. (7)) and depends on the masking ratio through the product of its two complementary fractions.
- Tests the mask-diversity prediction on CIFAR-10 CNN autoencoders, ImageNet-100 ViT-Base and a BERT-Medium pilot, finding that dynamic masking improves over static masking when stochastic cropping and flipping are removed, and that the gap narrows when those augmentations are restored (Section 5, Figures 1, 4, 5 and Table 1).

## Limits

- The recovery theorem is proved for the linear activation, zero ridge penalty, exactly mask-averaged objective (dynamic masking), Gaussian latent and spike priors, and a global minimizer; it gives a sufficient linear sample complexity that the source calls deliberately non-sharp and does not claim convergence of a particular algorithm (Section E).
- The replica predictions for finite $K$ and for nonlinear activations are heuristic replica-symmetric calculations, checked against simulations, not proved threshold theorems; the source notes that replica predictions concern continuous recovery transitions.
- The empirical evidence is on small-scale benchmarks (CIFAR-10, ImageNet-100, a BERT-Medium pilot) and the source states that whether mask diversity changes the learned information in larger models remains open (Section 6).
