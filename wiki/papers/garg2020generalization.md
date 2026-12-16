---
type: paper
title: "Generalization and Representational Limits of Graph Neural Networks"
authors: [Vikas K. Garg, Stefanie Jegelka, Tommi Jaakkola]
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning (ICML 2020), PMLR 119:3419-3430"
arxiv: "2002.06157"
summary: Proves data-dependent Rademacher generalization bounds for locally permutation-invariant message-passing GNNs through their node-wise computation trees, and shows local GNNs cannot decide several graph properties.
review: draft
---

## What it shows

- Defines locally unordered GNNs and the mean-field message-passing update with shared weights, locally permutation-invariant aggregation, and a node-wise readout.
- Proves representation limits for local GNNs (Propositions 1--5): there exist pairs of graphs that locally unordered (LU-) GNNs cannot distinguish but consistent port-numbered GNNs (CPNGNNs) can under some consistent port ordering, while other consistent port orderings leave CPNGNNs unable to distinguish them (Propositions 1--3); there exist consistent port orderings under which CPNGNNs and LU-GNNs cannot decide girth, circumference, diameter, radius, conjoint cycle, total number of cycles and $k$-clique (Proposition 4), whereas DimeNet with permutation-invariant readout cannot decide girth, circumference, diameter, radius or total number of cycles (Proposition 5).
- Shows that the empirical Rademacher complexity of GNNs on a sample of graphs is at most the expected empirical Rademacher complexity of their node-wise computation trees (Proposition 6).
- Bounds the empirical Rademacher complexity of the margin loss class of a GNN in terms of the branching factor of the computation trees, the depth, the embedding dimension, the parameter bounds and the number of training graphs (Proposition 7).
- Outlines an approach for extending the analysis to port-numbered messages through an injective sum-form aggregation (Proposition 8), and leaves a detailed generalization bound for consistent port-numbered GNNs for future work (Section 5.3).

## Limits

The generalization analysis is for locally permutation-invariant mean-field message-passing GNNs with shared weights and Lipschitz update functions, a bounded-norm node feature vector, bounded-degree computation trees and a margin loss; it does not give a risk bound with a closed-form constant for port-numbered GNNs. The representational limits are about local algorithms and do not say anything about training or sample complexity. The paper states no experiments for the generalization bounds.
