---
type: paper
title: "Do We Really Need Permutations? Impact of Model Width on Linear Mode Connectivity"
authors: [Akira Ito, Masanori Yamada, Daiki Chijiwa, Atsutoshi Kumagai]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2026"
arxiv: "2510.08023"
summary: Shows empirically that simply widening independently trained models, with softmax temperature calibration, connects them by weight averaging without any permutation, and explains it by layerwise exponentially weighted connectivity.
review: draft
---

## What it shows

- Demonstrates empirically, on MLP models on MNIST and FashionMNIST and VGG-11 and ResNet-20 models on CIFAR-10 (with CIFAR-100 in Appendix F.1), that widening two independently trained models is by itself sufficient for linear mode connectivity (LMC) by weight averaging, once the softmax temperature is calibrated, with no permutation search at all (Sections 1, 3, 4).
- Introduces layerwise exponentially weighted connectivity (LEWC): under widening, the output of each layer of the merged model is an exponentially weighted sum of the outputs of the corresponding layers of the two original models, so the merged model's output matches that of an ensemble of the two (Section 4, Definition 4.1).
- Proves that LEWC holds when weak additivity for ReLU activations and reciprocal orthogonality hold (Theorem 5.3), and that for high-dimensional Gaussian pre-activations the cosine similarity between the ReLU of a sum and the sum of the ReLUs converges to about 0.93 (Theorem 5.4).
- Measures that both sufficient conditions for LEWC, weak additivity and reciprocal orthogonality, hold more closely as the width grows, which the paper attributes first to the growth of the intermediate dimensionality and second to the low rank that widening induces, a property of wide trained models it cites to earlier work (Sections 5.2, 5.3, Figures 4-8), and that weakening weight decay breaks LEWC and its two sufficient conditions (Section 5.4, Figures 9, 10).
- Concludes that its mechanism differs from the intuition underlying permutation-based approaches to LMC, and that the merged model can be interpreted as an ensemble that uses a weighted average of the two models' logits (Sections 5, 6).

## Limits

The findings are empirical and confined to standard image classification with relatively simple architectures, since LEWC typically needs larger width multipliers than permutation-based merging; the paper leaves larger-scale models and other modalities to future work (Section 6). The connection between LEWC and the conjecture of [[entezari2022role]], which the paper states as its own Conjecture 1.1, is that permutation-free LMC is a different route to the same low-barrier property, not a proof or a refutation of the conjecture; that reading is the writer's, as the paper frames its contribution as an alternative mechanism and never compares its result with the conjecture.