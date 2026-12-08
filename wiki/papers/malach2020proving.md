---
type: paper
title: "Proving the Lottery Ticket Hypothesis: Pruning is All You Need"
authors: [Eran Malach, Gilad Yehudai, Shai Shalev-Shwartz, Ohad Shamir]
year: 2020
venue: Proceedings of the 37th International Conference on Machine Learning, PMLR 119:6682–6691
arxiv: "2002.00585"
summary: Proves that a sufficiently wide random ReLU network contains a weight-subnetwork that approximates any bounded target network, without any training.
review: draft
---

## What it shows

- For every bounded target ReLU network of depth `l` with bounded weights, a random network of depth `2l` and polynomial width contains, with high probability, a weight-subnetwork that approximates the target uniformly to within `epsilon`.
- The number of active weights in the subnetwork is of the same order as the number of parameters of the target network.
- For a depth-two target network, pruning a depth-three random network suffices, and a neuron-subnetwork of a random network is equivalent in power to a random features model.
- Weight-pruning a random network is computationally hard in the worst case: an efficient algorithm for finding an optimal weight-subnetwork would approximate the best depth-two network, which is hard under standard assumptions.

## Limits

The result is an existence statement about expressive power. It does not show that gradient descent or any efficient algorithm finds the subnetwork, nor that the subnetwork trains from its initialization in the sense of the original lottery ticket hypothesis. The width depends polynomially on the input dimension and on the target network's width and depth.
