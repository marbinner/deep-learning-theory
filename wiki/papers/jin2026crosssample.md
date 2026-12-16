---
type: paper
title: "C$^{2}$R: Cross-sample Consistency Regularization Mitigates Feature Splitting and Absorption in Sparse Autoencoders"
authors: [Haoran Jin, Xiting Wang, Shijie Ren, Hong Xie, Defu Lian]
year: 2026
venue: "International Conference on Machine Learning (ICML), 2026"
arxiv: "2606.30609"
summary: Models feature splitting and absorption as cross-latent feature leakage and proves per-sample sparsity objectives favor it, then proposes a cross-sample consistency regularizer that mitigates both.
review: draft
---

## What it shows

- Introduces a two-latent geometric model in which a residual latent acquires a fraction of a feature direction, so that splitting and full absorption correspond to complete leakage and partial absorption to partial leakage (Section 3, equations (5)–(6) and Table 2).
- Proves in Lemma 4.1 that per-sample sparsity objectives, specifically $\ell_1$ regularization and TopK, strictly favor feature splitting and absorption over the ideal orthogonal decomposition at equal reconstruction fidelity, using Minkowski's inequality for $\ell_1$ and a saving of one active latent for TopK (Section 4.1).
- Derives a cross-sample consistency condition that discourages the same feature from being represented by different latents across samples, and proposes C$^{2}$R, a regularization term added to the sparse autoencoder objective (Sections 4.2 and 5).
- Reports experiments on sparse autoencoders showing that C$^{2}$R reduces metrics of feature splitting and absorption while preserving reconstruction fidelity, with ablations and checks on other sparse autoencoder architectures (Section 6 and appendices).

## Limits

The theoretical analysis is a two-latent construction with an assumed activation pattern and equal reconstruction fidelity, not a theorem about the global minimizer of a general sparse autoencoder loss. The empirical evaluation uses selected models and datasets reported in the appendices, and the paper does not characterize which properties of an arbitrary activation distribution determine whether a wider dictionary splits a feature or recovers a missing one.
