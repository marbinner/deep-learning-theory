---
type: paper
title: "Law of Large Numbers and Central Limit Theorem for Trained Compositional Networks"
authors: [Ye Feng, Jianfeng Lu]
year: 2026
venue: arXiv preprint
arxiv: "2612.13817"
summary: A fixed-width residual network with inverse-depth scaling and depth-rescaled gradient flow converges to a continuum training dynamics with mean-square error of order one over the depth, and Gaussian fluctuations of that order.
review: draft
---

> [!notation]
> - $z_{\ell,L}$ — the state of the depth-$L$ network at layer $\ell$, in the source's notation; $z_{L,L}$ its output.
> - $F$ — the residual block, a map of the state and of the layer's parameters; the source writes it `\phi`, which this wiki renames because $\varphi$ is the activation function.
> - $\rho$ — the data distribution of the pair (input, label), in the source's notation.
> - $\mu^{0}$ — the initial path law of the continuum parameter, a law on paths in depth.
> - $s$ — a normalized depth in $[0,1]$; $\mu_{s}$ the marginal of the path law at depth $s$.
> - $\mathcal{Z}_{t}$ — the continuum forward state at training time $t$; the source writes it `Z_t`.
> - $P$ — the source's adjoint state, $P_{t}$ its value at training time $t$.
> - $G$ — the limiting Gaussian forward fluctuation field of the central limit theorem.
> - $T$ — the length of the training-time interval $[0, T]$ on which the results hold.
> - $C$ — the constant of the mean-square bound of the law of large numbers; $C_T$ its value on a time interval $T$.
> - $U$ — a trainable weight matrix in the source's examples of admissible blocks.

## What it shows

- Studies residual networks with [[Inverse-depth scaling of residual blocks|inverse-depth residual scaling]], $z_{\ell+1,L} = z_{\ell,L} + L^{-1}F(z_{\ell,L}, \theta_{\ell,L})$, at fixed state and parameter dimensions of each block, with the parameters independently initialized across layers from depth-dependent laws that are the marginals of a path law ([[Depth-dependent independent layer initialization from a path law]]) and trained by the gradient flow of the least-squares loss rescaled by a factor $L$ ([[Rescaled gradient flow on the least-squares loss]]), so that the parameters make order-one displacements over order-one training times at every depth.
- Formulates the self-consistent continuum training dynamics that is the large-depth limit: a path law whose depth marginals drive the continuum forward and adjoint states, which in turn drive the velocity field of the parameter paths, and proves its well-posedness, with the forward and adjoint states bounded and Lipschitz in depth and training time (Proposition 2.5, under Assumption 2.2).
- Proves a quantitative law of large numbers for the trained network ([[A trained residual network at fixed width converges to its continuum training dynamics with mean-square error of order one over the depth]], Theorem 3.4): the trained forward states, and with them the adjoints and the layer parameters averaged over layers, converge in mean square to the continuum counterparts of the self-consistent dynamics, uniformly over layers, over the inputs of the data support and over any fixed finite training-time interval, with error at most $C_T/L$ (Assumptions 2.2 and 2.3).
- Proves a functional central limit theorem at the scale $L^{-1/2}$ ([[The trained residual network at fixed width has Gaussian fluctuations of order one over the square root of the depth in training time and depth]], Theorem 4.5): the $\sqrt{L}$-scaled forward and adjoint fluctuations converge jointly in training time and depth to a centered Gaussian field that solves a coupled linear forward–adjoint–parameter system driven by a Gaussian field whose covariance is determined by the initialization laws and the continuum dynamics; the extra regularity needed is that the residual block be three times continuously differentiable with bounded third derivatives ([[Smooth residual block with bounded third derivatives]], Assumption 4.2).
- Draws two consequences of the central limit theorem: a functional central limit theorem for the training loss, whose limit is centered Gaussian and possibly degenerate (Corollary 4.6), and the prediction variability of two independently initialized trained networks, whose $\sqrt{L}$-scaled difference converges to $\sqrt{2}$ times the limiting fluctuation field, so that $L$ times the mean-square discrepancy of their outputs converges to twice the trace of the covariance operator of the fluctuation (Corollary 4.8). Remark 4.7 notes that at a time where the continuum loss vanishes the loss fluctuation is of order $L^{-1}$ while the output fluctuation is not.

## Limits

- The residual scaling is inverse in the depth and the gradient flow is rescaled by $L$ (Section 2.1): with the usual scaling the layerwise gradient is of order $L^{-1}$ and the parameters make only an $O(L^{-1})$ displacement over an $O(1)$ time interval, so the result says nothing about an unrescaled network trained on a fixed time scale.
- The residual block must have globally bounded derivatives up to second order, and up to third order for the central limit theorem (Assumptions 2.2 and 4.2). The paper's own examples are blocks with bounded weight parameterizations, such as $\tanh(U)\tanh(\tanh(W)\tanh(z))$ with trainable matrices $U, W$; a block of the form the source writes as `$U_{2}\sigma(U_{1}z)$`, with unconstrained trainable weight matrices, is outside the framework (Section 5).
- Training is the continuous-time gradient flow on the population least-squares loss over a fixed finite training-time interval $[0, T]$ (Section 5); no statement is made about discrete updates, about stochastic gradient descent, or about the behavior as $T \to \infty$.
- The width and the parameter dimension of every block stay fixed: the averaging is over the composition of layers, not over neurons within a layer, and the joint limit in which the depth and the width both grow is not covered (Sections 1.1 and 5).
- The data distribution has compact support in the input–label space (Assumption 2.2 (i)); the initial depth marginals must have finite second moments and be Lipschitz in depth in $L^2$ (Assumption 2.2 (iii), condition (11)).
- The initialization laws may vary with depth but are independent across layers (Assumption 2.3); correlated layerwise initializations are outside the framework.