---
type: paper
title: "PairNorm: Tackling Oversmoothing in GNNs"
authors: [Lingxiao Zhao, Leman Akoglu]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2020)"
arxiv: "1909.12223"
url: "https://openreview.net/forum?id=rkecl1rtwB"
summary: "Names oversmoothing in graph neural networks, where repeated graph convolutions make node representations indistinguishable, and proposes PairNorm, a center-and-scale normalization that lets deeper models hold their accuracy."
review: draft
---

## What it shows

- Attributes the drop in performance of deep [[Graph neural networks|GNNs]] partly to oversmoothing and distinguishes two readings of it: node-wise, where repeated [[Message-passing GNN|message passing]] makes the features of different nodes too similar, and feature-wise, where the features of every node converge to the same degree-dependent stationary point and lose their input signal ([[Oversmoothing (definition)]]).
- Gives two quantities, row-diff and col-diff, that measure the two readings, and reports that both fall monotonically as the number of graph convolutions grows in an SGC model, which removes every projection and nonlinearity and so leaves oversmoothing as the only candidate cause of a performance drop with growing depth ([[Oversmoothing in a GNN]]).
- Proposes PairNorm, a parameter-free normalization layer applied between the layers of any GNN: it centers the node features across nodes and rescales them so that the total pairwise squared distance over all pairs of node representations is a constant in every layer, equal to the total pairwise squared distance of the input features in the analysis, which the paper argues keeps the disconnected-pair term from shrinking below its original value while the connected term shrinks; the constancy is proved for the linear SGC convolution, and for GCN and GAT the source measures the distances empirically (Appendix A.6) ([[Oversmoothing in a GNN]]).
- Reports experiments on four benchmark datasets showing that PairNorm makes deeper GCN, GAT and SGC models more robust against oversmoothing, slowing the decay of their accuracy, and that in the missing-feature setting, where a subset of nodes carry no features and a deeper network is what recovers them, PairNorm-enhanced models reach a higher test accuracy than the models without it for most of the missing rates above zero, while at a missing rate of zero they perform similarly or slightly worse ([[Oversmoothing in a GNN]]).

## Limits

The paper gives no theorem: oversmoothing is quantified with the two empirical measures, and PairNorm is evaluated in experiments on four benchmark datasets, so its effect is observed, not proved. The row-diff and col-diff measures compare node representations with each other, not with the true labels, and the claim that repeated convolution drives the features to the degree-dependent stationary point is stated for the linear symmetrically normalized adjacency matrix (Eq. (1), with self-loops) and the paper gives no proof of it; the only derivation in the paper is the TPSD identity of Eq. (8) in Appendix A.1. The nonlinear GNNs the experiments use fall outside the argument. The paper itself notes that PairNorm does not raise absolute accuracy on the standard benchmarks, which need no more than a few layers, so its benefit shows only where deeper models are beneficial.
