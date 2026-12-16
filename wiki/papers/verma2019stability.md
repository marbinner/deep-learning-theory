---
type: paper
title: "Stability and Generalization of Graph Convolutional Neural Networks"
authors: [Saurabh Verma, Zhi-Li Zhang]
year: 2019
venue: "Proceedings of the 25th ACM SIGKDD International Conference on Knowledge Discovery and Data Mining (KDD 2019)"
arxiv: "1905.01004"
summary: Derives uniform-stability generalization bounds for single-layer graph convolutional networks, depending on the largest absolute eigenvalue of the graph filter and its independence from graph size.
review: draft
---

## What it shows

- Defines a single-layer graph convolutional neural network (GCNN) in full-graph and ego-graph form, with a graph convolution filter `g(L)` and largest absolute eigenvalue `\lambda_G^{max}` (Section 3.1).
- Proves a generalization-gap bound for a single-layer GCNN trained by SGD for `T` iterations, with Lipschitz and smooth loss and activation functions, in terms of `\lambda_G^{max}`, `T`, the number of training samples and a loss-dependent constant (Theorem 1).
- Proves that such a single-layer GCNN is uniformly stable with a stability parameter bounded by a quantity that grows like `(\lambda_G^{max})^{2T}` over the number of training samples (Theorem 3); Theorem 2 is the stability-to-generalization bound used with it for Theorem 1, not part of the proof of Theorem 3.
- Notes that if `\lambda_G^{max}` is independent of graph size the generalization gap decays at rate `O(1/\sqrt{m})` as the number of samples grows, whereas filters such as the unnormalized adjacency have eigenvalues growing with the graph size.
- Evaluates the generalization gap and parameter stability on citation networks with normalized and unnormalized graph filters (Section 5).

## Limits

The analysis is for single-layer GCNNs in a semi-supervised node-classification setting where the training examples are one-hop ego-graphs of a fixed graph. Extending the stability analysis to multilayer GCNNs is left for future work. The empirical evaluation is on citation networks and reports that the bounds are pessimistic in their dependence on the number of steps.
