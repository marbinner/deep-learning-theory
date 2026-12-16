---
type: paper
title: "Lipschitz regularity of deep neural networks: analysis and efficient estimation"
authors: [Kevin Scaman, Aladin Virmaux]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1805.10965"
summary: Shows that computing the exact Lipschitz constant of a two-layer ReLU network is NP-hard, and gives upper bounds through products of spectral norms and automatic differentiation.
review: draft
---

## What it shows

- The decision problem LIP-CST for a two-layer MLP with ReLU activation is NP-hard: given two matrices and a bound, deciding whether the Lipschitz constant of their composition with the ReLU is at most the bound is NP-hard (Problem 1 and Theorem 2). The proof reduces the problem to quadratic concave minimization on a hypercube by a choice of the two matrices (Section 3 and Appendix A).
- AutoLip, an upper bound on the Lipschitz constant of any function computed by a sequence of operations, gives for any MLP with 1-Lipschitz activation functions the product of the spectral norms of its weight matrices (Proposition 1). The paper presents AutoLip as a generic algorithm for upper bounding the Lipschitz constant of any automatically differentiable function (Section 4), with a power-method variant for large convolutions (Section 5).
- SeqLip improves the bound for sequential networks by splitting the computation per pair of consecutive layers, with heuristics for very large networks; the experiments report that it improves on existing upper bounds (Sections 6 and 7).
- An implementation of AutoLip in PyTorch is provided to estimate robustness or regularize a network with more precise Lipschitz estimates (Abstract and Section 1).

## Limits

- The NP-hardness result is for the exact computation of the Lipschitz constant of a two-layer ReLU MLP; the paper motivates approximation algorithms and does not claim that approximating the constant is hard.
- The product of spectral norms of Proposition 1 is an upper bound, not the exact constant; the abstract and introduction note that existing methods may significantly overestimate the constant.
- SeqLip and its heuristics exploit the sequential computation graph of an MLP, and the experiments are on the networks and settings of Section 7 rather than a general architecture.
