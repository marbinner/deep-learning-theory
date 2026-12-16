---
type: paper
title: "On the Convergence of Stochastic Extragradient for Bilinear Games using Restarted Iteration Averaging"
authors: [Chris Junchi Li, Yaodong Yu, Nicolas Loizou, Gauthier Gidel, Yi Ma, Nicolas Le Roux, Michael I. Jordan]
year: 2022
venue: "Proceedings of the International Conference on Artificial Intelligence and Statistics (AISTATS 2022)"
arxiv: "2107.00464"
summary: Analyzes same-sample stochastic extragradient with iteration averaging and restarting on stochastic bilinear games, proving convergence of the averaged iterates despite the oscillation of the last iterate.
review: draft
---

## What it shows

- Eq. (2): same-sample stochastic extragradient on the stochastic bilinear minimax problem, where the extrapolation and update steps share the random coupling matrix and intercept noise.
- Theorem 3.1: under Assumptions 2.1 and 2.2 with equal dimensions and a suitable constant step size, the uniformly averaged iterates converge in expected squared error at rate $O(1/(K+1))$ plus $O(1/(K+1)^2)$ from the initialization.
- Theorem 3.2: periodic restarting from the averaged iterate gives exponential forgetting of the initialization and the same optimal statistical rate when the smallest eigenvalue of the mean coupling matrix is known.
- Theorem 3.3: in the interpolation setting where the intercept noise vanishes, averaging with scheduled restarting gives an accelerated rate replacing the condition number by its square root.
- Appendix A, Theorems A.1 and A.2: the last iterate of same-sample SEG on a stochastic bilinear game contracts only to a fixed neighborhood of the equilibrium when the intercept noise is nonzero, and no step-size schedule in the stated range can make its expected squared error go to zero in general.

## Limits

- The main convergence result is for the averaged iterate of stochastic extragradient, not for the last iterate and not for alternating gradient descent-ascent.
- The analysis assumes the stochastic bilinear game structure, square full-rank mean coupling, and the finite moment and independence conditions of Assumptions 2.1 and 2.2; it does not cover a general nonconvex GAN.
- The paper notes that independent-sample SEG can diverge (citing Chavdarova et al., 2019, Theorem 1) but does not give a theorem comparing same-sample and independent-sample alternating updates.
