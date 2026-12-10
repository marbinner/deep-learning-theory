---
type: paper
title: "Curse of Dimensionality in Neural Network Optimization"
authors: [Sanghoon Na, Haizhao Yang]
year: 2026
venue: "Information and Inference: A Journal of the IMA 15(2), iaag009"
doi: "10.1093/imaiai/iaag009"
arxiv: "2502.05360"
summary: Proves that for some targets with a bounded number of derivatives on the cube, the population risk of a shallow network under gradient flow cannot fall faster than a power of the training time whose exponent grows with the dimension.
review: draft
---

## What it shows

- There are functions with a bounded number of derivatives on the cube, the number below half the dimension, that a Barron function of bounded norm approximates in the L_p norm no better than a rate of order the norm to the power minus twice the smoothness over the dimension minus twice the smoothness (Theorem 4.1), so this class of smooth functions is not contained in the Barron space (Corollary 4.2).
- For such a target, the parameter distribution of a shallow network under the 2-Wasserstein gradient flow of the population or the empirical risk obeys a lower bound on the population risk: for every exponent above four times the smoothness over the dimension minus twice the smoothness, that power of the time times the risk is unbounded along a sequence of times (Theorem 4.3). The bound holds uniformly in the network width and in the number of samples.
- The same lower bound holds for finite-width shallow networks with a locally Lipschitz activation whose Lipschitz constant on a symmetric interval grows as a power of its argument, with the exponent adjusted by that power (Theorem 4.4).

## Limits

The lower bounds of Theorems 4.3 and 4.4 are worst case over the target: they exhibit one hard target for each smoothness and dimension, not a statement about every target of that smoothness. Theorem 4.3 is about gradient flow in the mean-field description of a shallow network; Theorem 4.4 is about a finite-width network with a fixed number of neurons; Theorem 4.1 is an approximation bound, not a statement about training. None is about deep networks; the source says the flow captures gradient descent and stochastic gradient descent training with small step sizes (Section 7). The data distribution is uniform on the cube, and the population risk is then one half of the squared L_2 norm (Section 3). Theorem 4.3 assumes nothing on the number of samples or the width; Theorem 4.4 is for a fixed width and holds uniformly only in the number of samples, so neither separates the approximation error from the optimization error.
