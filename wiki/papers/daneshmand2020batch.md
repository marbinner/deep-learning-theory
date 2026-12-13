---
type: paper
title: "Batch Normalization Provably Avoids Rank Collapse for Randomly Initialised Deep Networks"
authors: [Hadi Daneshmand, Jonas Kohler, Francis Bach, Thomas Hofmann, Aurelien Lucchi]
year: 2020
venue: "Advances in Neural Information Processing Systems (NeurIPS) 2020"
arxiv: "2003.01652"
summary: Shows that the representations of random deep linear networks collapse to rank one as the depth grows, even with residual connections, and proves that batch normalization keeps their average rank of order the root of the width.
review: draft
---

## What it shows

- Without normalization, a deep linear network with independent standard Gaussian weights, with or without residual connections of a fixed scale, maps its inputs to representations that, divided by the norm of the product of its layers, converge to a rank-one matrix as the depth grows (its Lemma 3). The proof applies a theorem of Bougerol on products of random matrices.
- With batch normalization after each residual layer, the soft rank of the representations, averaged over the layers, is almost surely at least of order the square root of the width as the depth grows. This holds for a small enough scale of the residual branch and under further technical assumptions (its Theorem 2, formally its Theorem 14). The soft rank counts the singular values above a threshold, and a stable-rank-like quantity bounds it from below (its Lemma 1).
- Experiments show the same contrast for ReLU networks, and relate the rank at initialization to how well networks train. A pre-training step that raises a lower bound on the rank of the representation of every layer lets stochastic gradient descent on networks without batch normalization outperform networks with it (its Section 4).

## Limits

The proofs are for linear networks at initialization, with square weight matrices of one width (its Appendix E treats varying widths). The results on ReLU networks and on training are empirical.

The arXiv title says "Rank Collapse"; the NeurIPS proceedings print the title as "Batch normalization provably avoids ranks collapse for randomly initialised deep networks".
