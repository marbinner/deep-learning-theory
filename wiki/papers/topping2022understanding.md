---
type: paper
title: "Understanding over-squashing and bottlenecks on graphs via curvature"
authors: [Jake Topping, Francesco Di Giovanni, Benjamin Paul Chamberlain, Xiaowen Dong, Michael M. Bronstein]
year: 2021
venue: "International Conference on Learning Representations (ICLR 2022)"
arxiv: "2111.14522"
summary: "Describes over-squashing in message-passing neural networks through the Jacobian of node representations, proves that negatively curved edges cause it, and proposes a curvature-based graph rewiring."
review: draft
---

## What it shows

- Describes [[Oversquashing (definition)|over-squashing]] of a [[Message-passing GNN|message-passing neural network]] (MPNN) through the sensitivity of a node's representation to a distant input feature, and bounds that sensitivity by a power of the normalized augmented adjacency matrix: with bounded derivatives of the message and update functions, the sensitivity of a node's representation to a feature at distance one more than the depth decays exponentially on a binary tree ([[The dependence on a distant feature decays with a power of the adjacency]]).
- Introduces the Balanced Forman curvature of an edge, a combinatorial curvature that lower-bounds the Ollivier curvature, and proves that edges with curvature at most a negative constant force the representations of many nodes at distance two to depend only weakly on the feature of one endpoint ([[Negatively curved edges cause over-squashing]]).
- Shows that a positive curvature bound bounds the Cheeger constant (Proposition 5) and, in the version the note quotes, the graph diameter (Corollary 3), and that a personalized-PageRank rewiring cannot improve the Cheeger constant arbitrarily well (Theorem 6), so that a diffusion rewiring such as DIGL might fail to reduce the bottleneck.
- Proposes Stochastic Discrete Ricci Flow (SDRF), a rewiring that adds an edge supporting the most negatively curved edge and removes the most positively curved one, and reports that on nine node-classification datasets it improves over the baseline in every case, with the largest gains on the low-homophily datasets, while changing the graph far less than DIGL does ([[Graph rewiring by curvature improves node classification and preserves the graph]]).

## Limits

The theorems hold for simple, unweighted, connected graphs and MPNNs with scalar node features and bounded-derivative message and update functions; the source says its results "do not currently extend to multi-graphs" and that its methodology is "agnostic to information beyond the graph topology, such as node features". The experiments are on semi-supervised node classification with a GCN base model and hyperparameters tuned per dataset and preprocessing; the Jacobian improvement the source attributes to the rewirings is read off figures, not measured against a closed form. The curvature is a property of the input graph alone, so the theory says nothing about how the weights of a trained network shape the bottleneck, and the bound of the curvature theorem is an average over a set of nodes whose size depends on a constant, not a per-edge statement.