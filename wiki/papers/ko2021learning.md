---
type: paper
title: "Learning to Pool in Graph Neural Networks for Extrapolation"
authors: [Jihoon Ko, Taehyung Kwon, Kijung Shin, Juho Lee]
year: 2021
venue: "arXiv preprint arXiv:2106.06210"
arxiv: "2106.06210"
summary: Introduces generalized norm-based pooling (GNP), proves a one-layer GNN with GNP learns the harmonic task in the NTK regime, and reports that it extrapolates on graph, node and set tasks.
review: draft
---

## What it shows

- Defines generalized norm-based pooling (GNP), a learnable $L^p$-norm-like pooling function that includes sum, mean, max and min as special cases (Section 3.1).
- Proves that a one-layer GNN with GNP, trained with squared loss in the NTK regime when every node has the scalar feature $1$, learns the harmonic task function (Theorem 1 and Appendix A.2); the proof aligns the graph neural tangent kernel feature map with the harmonic target and argues that it extrapolates.
- Proves that one-layer GNNs with sum-aggregation and max-readout trained with squared loss in the NTK regime do not extrapolate well on the harmonic task (Theorem 2 and Appendix A.2).
- Reports experimentally that a network with GNP extrapolates on graph-level, node-level and set-level tasks — a one-GIN-layer model for graph-level tasks, a three-GIN-layer model for node-level tasks, and a model with one fully connected layer before the pooling function and another after for set-level tasks (Section 4.1) — including that it is the only successful model on the harmonic and inverse-node-count graph tasks among the pooling functions compared (Section 4 and Tables 1–3).

## Limits

- The theorem is for a one-layer GNN with the sum-aggregation and GNP-readout form of Eq. (5), the same scalar node feature $1$, the harmonic target and the NTK regime; it does not prove that a finite-width GNN trained by standard optimizers extrapolates, nor that GNP works for every task or architecture.
- The experiments choose hyperparameters by validation loss, and the source does not report an extrapolation error bound for the finite-width trained models.
- The proof of Theorem 1 assumes linear algorithmic alignment as a hypothesis and proceeds under it, and it evaluates the GNTK minimum-norm solution at a particular setting of the GNP parameters; it does not show that gradient-based training of the GNP parameters converges to that setting.
