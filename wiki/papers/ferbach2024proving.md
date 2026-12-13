---
type: paper
title: "Proving Linear Mode Connectivity of Neural Networks via Optimal Transport"
authors: [Damien Ferbach, Baptiste Goujaud, Gauthier Gidel, Aymeric Dieuleveut]
year: 2024
venue: "International Conference on Artificial Intelligence and Statistics (AISTATS) 2024"
arxiv: "2310.19103"
summary: Proves that two wide two-layer networks trained independently by SGD in the mean-field regime are linearly mode connected after a permutation of their hidden units, and bounds the widths needed by deep ones.
review: draft
---

## What it shows

- Two two-layer networks in the mean-field regime, trained independently by one-pass stochastic gradient descent with small steps, for the same time and from the same distribution of initial weights: once the width is large enough, with high probability, a permutation of the hidden units of one makes the loss along the straight line between them at most the interpolation of their losses plus any given tolerance (its Theorem 3.1 and Corollary 3.2). The activation is bounded and Lipschitz, which excludes the ReLU.
- The proof reads the neurons of each trained network as nearly independent samples of the same distribution, the solution of the mean-field equation at that time. It then matches the two sets of samples by optimal transport, which between two empirical measures of the same size is a permutation.
- For deep networks whose neurons have independent weights, as at initialization, it bounds the widths at which linear mode connectivity modulo permutation holds (its Sections 4 and 5). The width that a layer needs is a power of the inverse of the tolerance, whose exponent is the width of the layer below (its Lemma 5.1 and Theorem 5.2). A lower bound on how close a permutation can bring two independent weight matrices shows that this rate is tight (its Theorem 5.3). For a two-layer network at initialization this improves the width of [[entezari2022role]]. Weights that are close to a low-dimensional set need smaller widths (its Theorem 5.4).
- Experiments on MNIST relate the dimension of the distribution of the trained weights of a layer to how well linear mode connectivity holds after weight matching (its Section 6).

## Limits

The result for trained networks is for two-layer networks, in the mean-field regime, with a bounded activation and inputs of bounded support. The results for deep networks assume neurons with independent weights, which the source says is true at initialization and for trained two-layer networks, and leaves open for trained deep networks.
