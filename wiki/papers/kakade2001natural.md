---
type: paper
title: "A Natural Policy Gradient"
authors: ["Sham M. Kakade"]
year: 2001
venue: "Advances in Neural Information Processing Systems 14 (NIPS 2001)"
url: "https://papers.nips.cc/paper_files/paper/2001/hash/4b86abe48d358ecf194c56c69108433e-Abstract.html"
aliases: [kakadeNatural]
summary: "Introduces the natural policy gradient, preconditioned by the inverse Fisher information matrix, and shows it reaches the optimal policy faster in a two-state MDP and Tetris, though the standard gradient starts faster in the MDP."
review: draft
---

## What it shows

- Defines the natural policy gradient as the steepest descent direction of the average reward under the Fisher information metric of the policy, averaged over the stationary distribution of the states; the per-state Fisher matrix is invariant to the parameterization, up to a scale, but the averaged metric is not: the weighting by the stationary distribution makes it depend on the parameters of the MDP's transition model (Section 2, after Equation (3)) and makes it non-invariant under a rescaling of the parameters (Section 5).
- Proves that the weights of the linear compatible function approximator that minimizes the squared error to the action value are the natural gradient, so a compatible actor-critic takes the natural-gradient step (Theorem 1).
- For policies in the exponential family, proves that a sufficiently large step in the natural-gradient direction leads to the action that maximizes the compatible approximation, so the natural gradient moves toward a greedy policy-improvement step (Theorem 2); for a general parameterized policy, proves that the first-order change of the policy is toward the action of highest approximated value (Theorem 3).
- Reports on a one-dimensional linear quadratic regulator, a two-state MDP and Tetris that the natural gradient reaches the optimal policy much faster than the standard gradient (by a factor of $10^7$ in the two-state MDP), although the standard gradient increases the average reward faster at the start, and that in a smaller Tetris the standard gradient eventually reaches the same performance (Section 5, Figures 1 and 2).

## Limits

- The theory is for a finite MDP with an ergodic policy and the undiscounted average reward; the paper gives no convergence guarantee for the natural-gradient iteration (Sections 2 and 6).
- The Fisher information matrix can become singular as the policy becomes deterministic, and the experiments add about $10^{-3}$ times the identity matrix to it to keep it invertible (Section 5).
- The paper argues that the Fisher metric does not necessarily converge to the Hessian of the average reward and is not necessarily asymptotically efficient (Section 4).
- The experiments are three: a one-dimensional LQR, a two-state MDP and Tetris, the last a high-dimensional game; the paper reports no comparison on a standard benchmark suite (Section 5).
