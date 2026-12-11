---
type: paper
title: "On the Computational Efficiency of Training Neural Networks"
authors: [Roi Livni, Shai Shalev-Shwartz, Ohad Shamir]
year: 2014
venue: "Advances in Neural Information Processing Systems 27 (NIPS 2014)"
arxiv: "1410.1141"
summary: Reviews and extends hardness results for training neural networks, and gives positive results for sufficiently over-specified networks and for constant-depth polynomial networks.
review: draft
---

## What it shows

- Under the average-case complexity assumption of Daniely, Linial and Shalev-Shwartz (2014), no efficient algorithm learns a threshold network of depth $t\ge 2$ and superconstant size over the Boolean cube, even in the realizable case and even with improper learning (Corollary 1); the earlier Theorem 2 of Klivans and Sherstov (2006) gives the corresponding hardness for $k$ a constant power of $d$ halfspaces under a cryptographic assumption. The result transfers to sigmoidal and ReLU networks whose input weights are not bounded, and to the same networks with an $\ell_1$ bound of order $d$ on each neuron (Corollary 2).
- The hardness comes from intersections of halfspaces: a depth-two threshold network computes the conjunction of its hidden units, and learning intersections of halfspaces is hard for $k$ a constant power of $d$ under a cryptographic assumption (Theorem 2, quoted from Klivans and Sherstov 2006), and for $k$ growing without bound under the different complexity assumption of Daniely, Linial and Shalev-Shwartz (2014).
- On the positive side, if the last hidden layer is at least as wide as the number of training examples, then with high probability over a random choice of the lower weights the last layer can be fitted exactly by a convex problem, so global optima are easy to find for extremely over-specified networks (Section 2).
- Constant-depth polynomial networks, with the squared activation, are learnable in polynomial time by a linearization over monomials; depth of order $\log d$ is not (Section 4.2).

## Limits

- The negative results are conditional on an average-case complexity assumption, and they are worst-case over the data distribution: they say that no efficient algorithm succeeds on every distribution, not that a particular algorithm fails on a particular distribution.
- The positive result of Section 2 needs a hidden layer at least as wide as the sample size, and the paper says such a network will overfit in any reasonable scenario; it is an observation about the optimization problem, not a learning guarantee.
- The paper concerns feed-forward networks with a single output and binary labels; it does not state a lower bound for regression or for a specific optimizer.
