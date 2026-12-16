---
type: paper
title: "Globally Gated Deep Linear Networks"
authors: [Qianyi Li, Haim Sompolinsky]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2210.17449"
summary: Introduces globally gated deep linear networks, whose linear pathways are multiplied by fixed shared input-dependent gates, and solves finite-width Bayesian learning by kernel shape renormalization.
review: draft
---

## What it shows

- Defines the globally gated deep linear network (GGDLN), in which each neuron in a layer has `M` dendritic branches and branch `m` is multiplied by a fixed input-dependent gate `g_m(x)` shared across all neurons and layers, with no gate at the input layer (Section 2, Eq. (1)).
- Shows that the network is linear in an effective input whose coordinates are products of `L` gates times an input coordinate, giving memory capacity `P <= N_0 binom(M+L-1, L)` when `N >> M^L` (Section 2, Memory Capacity).
- Sets up the Bayesian posterior with a Gaussian prior and a mean-squared-error likelihood, and derives the infinite-width Gaussian process kernel `K_GP(x,y) = (sigma^2 g(x)^T g(y) / M)^L K_0(x,y)` (Section 2).
- Derives kernel shape renormalization in the finite-width thermodynamic limit `P, N -> infinity` with `P/N = O(1)` and `M, L = O(1)`: for one hidden layer the Gaussian process kernel is replaced by a kernel containing an `M x M` order parameter `U_1` that solves a self-consistent equation, and `U_1` equals the posterior average of the normalized readout-weight Gram matrix across gating branches (Section 3, Eqs. (5) to (8); Appendix A).
- Extends the derivation to multiple hidden layers with one order parameter matrix per layer (Appendix A.2), and applies the theory to width dependence and feature selection with localized gates (Section 4.1, Figure 2), regularization strength (Figure 3), the number and pretraining of gates on MNIST (Figure 4), the slowing of kernel flattening with depth (Section 4.2, Figure 5), and multiple tasks with bottom-up or combined top-down and bottom-up gates (Section 5, Figures 6 and 7).

## Limits

- The finite-width theory is asymptotic: it takes `P, N -> infinity` at fixed ratio with `M` and the number of hidden layers `L` fixed, while the order parameters of a network with `L` hidden layers have size up to `M^L x M^L`, so for moderate `M` a finite `N` can leave the regime as depth grows (Section 6).
- The theory describes the posterior distribution at equilibrium, which the source relates to Langevin dynamics with the MSE cost and Gaussian prior; it does not describe the learning dynamics of gradient descent, and comparisons with gradient descent are qualitative (Section 3; Appendix B.2 and C.5).
- The gates are fixed during supervised learning, and the paper studies unsupervised pretraining of gates only as a numerical strategy; a full theory of the thermodynamic limit of networks with local nonlinearities such as ReLU, of learnable gates, and of sequential learning dynamics remains open (Sections 4.1 and 6).
