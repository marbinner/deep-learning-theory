---
type: paper
title: "Subspace-Aware Sparse Autoencoders for Effective Mechanistic Interpretability"
authors: [Seyed Arshan Dalili, Mehrdad Mahdavi]
year: 2026
venue: "arXiv preprint"
arxiv: "2606.06333"
summary: Shows that standard sparse autoencoders split multi-dimensional features because reconstructing them with few decoder directions requires many atoms or lowers the L1 risk, and proposes subspace-aware autoencoders.
review: draft
---

## What it shows

- Argues that a standard sparse autoencoder assigns one decoder direction per latent and therefore can fragment a multi-dimensional feature across many atoms (Section 3).
- Defines the $k$-sparse covering number of a feature subspace and proves, under a local richness assumption, that covering a feature of dimension at least two with fewer active decoder directions than that dimension requires at least a number of atoms growing as a power of the reciprocal reconstruction error, while an orthonormal basis of the subspace suffices once as many directions may be active as the dimension (Definition 1, Assumption 1 and Theorem 1, Section 3.1).
- Proves that for a feature supported on a sphere in a subspace of dimension at least two, adding a non-basis decoder direction to an orthonormal basis strictly lowers the $\ell_1$-regularized population risk even though the basis already spans the subspace (Theorem 2 and Proposition 2, Section 3.2).
- Introduces Subspace-Aware Sparse Autoencoders (SASA), with learned subspaces and sparse group gating, proves recovery of a single-feature subspace at the population optimum, and reports lower absorption on GPT-2 and Mistral-7B and, in matched-budget GPT-2 comparisons, lower absorption for concept families and more accurate prediction of their members at a reconstruction cost (Sections 4 and 6).

## Limits

The theoretical results concern an $\ell_1$-regularized single-feature slice or superposition of multi-dimensional linear features with a fixed decoder and optimized codes; the paper says they do not establish preferences under other sparsity objectives and mechanisms such as TopK. The empirical evidence on real models measures absorption and concept-family prediction for selected concept families, not whether a wider standard dictionary splits a feature or recovers a missing one across arbitrary activation distributions.
