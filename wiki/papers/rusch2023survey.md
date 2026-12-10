---
type: paper
title: "A Survey on Oversmoothing in Graph Neural Networks"
authors: [T. Konstantin Rusch, Michael M. Bronstein, Siddhartha Mishra]
year: 2023
venue: "arXiv preprint"
arxiv: "2303.10993"
summary: "Defines oversmoothing as the exponential convergence of a node-similarity measure, reviews the measures and mitigations, and reports exponential decay in deep GCN, GAT and GraphSAGE models."
review: draft
---

## What it shows

- Defines a node-similarity measure as a non-negative function of the node features that is zero exactly when all nodes carry the same feature vector and is subadditive, and defines over-smoothing with respect to such a measure as its exponential convergence to zero with the number of layers; a remark extends the definition to a disconnected graph component by component ([[Oversmoothing as exponential convergence of a node-similarity measure]]).
- Gives the Dirichlet energy of the node features and its square root as the canonical node-similarity measure, and argues that the mean average distance that earlier work used fails the conditions of the definition and should not be used as a measure ([[Dirichlet energy of the node features]]).
- Reports that on the Texas, Cora and Cornell5 graphs, with the input features of Cora replaced by standard normal draws, the Dirichlet energy and the mean average distance of the features of GCN, GAT and GraphSAGE fall exponentially with the number of layers, and cites a ten-by-ten grid result of earlier work without naming the architectures measured there ([[The Dirichlet energy of deep GNN features falls exponentially]]).
- Reviews methods that mitigate over-smoothing in three groups — normalization and regularization, a change of the propagation dynamics, and residual connections — and reports that in its experiments DropEdge and a residual GCN still over-smooth, while GraphCON, G2, PairNorm and GCNII keep the Dirichlet energy approximately constant (the source's Figure 2).
- Reports that a deep GCN with a bias term keeps its Dirichlet energy approximately constant while its test accuracy still falls with depth, and reads this as evidence that mitigating over-smoothing is necessary but not sufficient for a deep GNN that performs well (the source's Section 5).

## Limits

The survey is an arXiv preprint. Its definition is a proposed unification, not a theorem about any particular architecture: whether a given GNN over-smooths is a separate question, answered for the models it measures by the exponential decay it reports. The empirical study replaces the input features of Cora by standard normal draws and does not say what features the Texas and Cornell5 graphs carry, so where the replacement is reported it measures the propagation of random features and not of the dataset's own features, and the authors say they are interested "only in the dynamics" of the measures. The reported convergence is measured over at most 128 layers.