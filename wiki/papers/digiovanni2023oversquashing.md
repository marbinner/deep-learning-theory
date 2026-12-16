---
type: paper
title: "On Over-Squashing in Message Passing Neural Networks: The Impact of Width, Depth, and Topology"
authors: [Francesco Di Giovanni, Lorenzo Giusti, Federico Barbero, Giulia Luise, Pietro Liò, Michael M. Bronstein]
year: 2023
venue: "International Conference on Machine Learning (ICML 2023)"
arxiv: "2302.02941"
summary: "Proves that width can mitigate over-squashing at a global cost in sensitivity, that depth turns over-squashing into vanishing gradients, and that the graph topology enters through access time, commute time and the Cheeger constant."
review: draft
---

## What it shows

- Extends the earlier Jacobian sensitivity bound ([[The dependence on a distant feature decays with a power of the adjacency]]) to vector-valued node features and proves that the width enters the sensitivity bound through a model factor depending on the activation Lipschitz constant, the maximal weight entry and the width, raised to the depth and multiplying a power of the message-passing matrix ([[Width enters the sensitivity bound of a message-passing network]]).
- Proves that when the network is evaluated at a number of layers comparable to the distance between two nodes, at the distance or up to less than twice it, with aggregation coefficient at most one, the sensitivity bound depends on the width, the minimum degree and the number of walks between them, and decays exponentially in the distance when the width and weight scale is small relative to the degree and the two nodes are badly connected, meaning the number of walks between them is small ([[Over-squashing occurs between distant nodes at depth comparable to their distance]]).
- Proves that when the depth is large, a message-passing network with residual and aggregation weights and a quadratic loss has gradients that decay exponentially with depth under a spectral-norm condition, so depth cannot be used freely to relieve over-squashing ([[Deep message-passing networks suffer vanishing gradients]]).
- Relates over-squashing to random walks: a high access time forces a lower bound on the Jacobian obstruction ([[High access time lower-bounds the Jacobian obstruction]]), and the symmetric Jacobian obstruction is comparable to the commute time divided by twice the number of edges ([[Commute time bounds the symmetric Jacobian obstruction]]).
- Proves that the symmetric obstruction is at most a constant over the square of the Cheeger constant ([[A larger Cheeger constant bounds the symmetric Jacobian obstruction]]), justifying spectral rewiring that increases the Cheeger constant.
- Validates the width and topology bounds on synthetic graph-transfer tasks across distances, hidden widths and the CrossedRing, Ring and CliquePath topologies, where wider networks solve larger distances and CliquePath is the hardest topology (Section 3 and Section 4.1, Figures 2 and 3).

## Limits

The theory concerns message-passing networks that weight each edge contribution equally up to degree normalization (the class of Eq. (2)); the source says attention and gating can prune the graph and are left for future work. The topology bounds of Section 5, in particular Theorem 5.5, hold in expectation over activation patterns or the nonlinearity, while the width and depth bounds of Sections 3 and 4 are deterministic; the source does not address the resolution of the readout. The width bound is a worst-case upper bound that increases sensitivity for every pair of nodes, and the source notes that increasing width or weight scale may hurt generalization by overfitting; it does not prove that training finds weights that exploit width. The graph results depend on the topology alone, not on node features or on learned weights beyond their norms and singular values, and the experiments are synthetic graph-transfer tasks and, in Appendix F, synthetic signal-propagation experiments on the PROTEINS, NCI1, PTC and ENZYMES datasets, rather than real-world long-range benchmarks. The source does not analyze noisy graphs or noise in the distant signal, and its distance and commute-time quantities are properties of the underlying graph.
