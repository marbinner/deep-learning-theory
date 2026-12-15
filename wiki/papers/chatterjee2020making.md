---
type: paper
title: "Making Coherence Out of Nothing At All: Measuring the Evolution of Gradient Alignment"
authors: [Satrajit Chatterjee, Piotr Zielinski]
year: 2020
venue: "arXiv preprint"
arxiv: "2008.01217"
summary: Introduces the coherence metric alpha and m-coherence of per-example gradients, proves its basic properties, and measures its evolution during ResNet-18 and Inception training on ImageNet with and without label noise.
review: draft
---

## What it shows

- Defines the coherence of a distribution of gradients as the expected inner product of two independent gradients divided by the expected squared norm of one, and the sample coherence as the number of examples that one example helps on average; it is bounded between 0 and 1 and invariant to scale (Sections 3 and 4, Theorems 1 and Lemma 2).
- Proves that averaging independent gradients raises coherence unless it is already 0 or 1, and that mixing zero gradients into a distribution scales coherence by the probability of a non-zero gradient (Section 4, Theorem 3, Corollary 3.1 and Lemma 4).
- Measures the evolution of sample coherence during ResNet-18 training on ImageNet: with real labels it starts high and falls towards the orthogonal limit of 1 as examples are fitted, while with random labels it starts low, rises to a peak in the hundreds, and then falls; across noise levels it follows a broad rise and fall, and Inception shows a similar trajectory (Section 5, Figures 1 and 2).

## Limits

The metric facts are statements about a probability distribution on vectors in a Euclidean space and impose no model or learning setup. The experiments are observations on ResNet-18 and Inception-V3 trained on ImageNet with the optimizer, batch size and schedule stated in Section 5; the paper states that the reasons for the increase in coherence during training are not clear and that the theory does not explain where coherence comes from.
