---
type: paper
title: "Mean-Field Langevin Dynamics: Exponential Convergence and Annealing"
authors: [Lénaïc Chizat]
year: 2022
venue: Transactions on Machine Learning Research
arxiv: "2202.01009"
doi:
summary: Proves exponential convergence of mean-field Langevin dynamics under a uniform log-Sobolev inequality, studies annealed dynamics with logarithmic cooling, and verifies the condition for certain wide two-layer networks.
review: draft
---

## What it shows

- Studies the mean-field Langevin dynamics—the many-particle and small-step limit of noisy particle gradient descent (NPGD), called the Mean-Field Langevin dynamics in Hu et al. [2021]—and writes it as the `W_2` gradient flow of the convex measure-valued objective plus entropy `F_\tau(\mu)=G(\mu)+\tau H(\mu)` (Section 1, Eqs. (1), (5) and (11)).
- Under a uniform log-Sobolev inequality along the dynamics, proves exponential convergence of the free-energy gap at rate `2\tau\rho_\tau`, together with bounds on the relative entropy and squared `W_2` distance to the minimizer (Theorem 3.2 and Corollary 3.3).
- Proves that the annealed dynamics with temperature `\tau_t=\alpha/\log t`, for `\alpha` large enough and log-Sobolev constants bounded below by `C_0\mathrm{e}^{-\alpha^* /\tau}`, converges in value to the unregularized minimum at rate of order `\log\log t/\log t` (Theorem 4.1).
- Shows that for a two-layer risk with squared or logistic loss, a bounded smooth feature map and weight decay, the uniform log-Sobolev inequality holds with an explicit constant, and for the squared loss under a bounded conditional label mean (Proposition 5.1).

## Limits

The analysis relies on the noise: the source says it misses the specific structure of the objective that lets noiseless dynamics converge in some settings. The entropy term introduces an additional regularization beyond weight decay, which may hurt statistical performance. The vanilla two-layer parameterization `\Phi(z,x)=a\varphi(b^\top z)` is unbounded and is not covered by Proposition 5.1, and ReLU also lacks smoothness; the source states adapting the method to ReLU as future work.
