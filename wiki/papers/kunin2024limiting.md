---
type: paper
title: "The Limiting Dynamics of SGD: Modified Loss, Phase Space Oscillations, and Anomalous Diffusion"
authors: [Daniel Kunin, Javier Sagastuy-Brena, Lauren Gillespie, Eshed Margalit, Hidenori Tanaka, Surya Ganguli, Daniel L. K. Yamins]
year: 2021
venue: "Neural Computation (2024) 36 (1) 151-174"
arxiv: "2107.09133"
doi: 10.1162/neco_a_01626
summary: Models SGD with momentum as an underdamped Langevin equation, solves it for linear regression as an Ornstein-Uhlenbeck process driven by a modified loss, and checks the predictions on ImageNet.
review: draft
---

The title is the arXiv rendering's; the published version hyphenates it as "Phase-Space Oscillations".

> [!notation]
> - $\Psi$ — the modified loss that drives the limiting dynamics in phase space, in place of the training loss.
> - $J$ — the probability current of the Fokker-Planck equation of the limiting dynamics.
> - $\beta$ — the momentum parameter: the factor by which the velocity of the last step is multiplied at every step.

## What it shows

- Resuming training of pre-trained convolutional networks on ImageNet, the squared norm of the step-to-step displacement stays near a constant across five architectures, while the squared distance from the point where training stopped grows as a power law in the number of steps, an exponent the source reads as the exponent of anomalous diffusion (Section 2, Figure 1).
- SGD with momentum and weight decay is the Euler discretization of an underdamped Langevin equation: writing the update as a finite difference and keeping the second-order error term gives a second-order ODE, and a Gaussian batch-gradient error with covariance $\Sigma/B$ gives the fluctuating force (Section 4, Assumptions 1 and 2, Eqs. (2)–(6)).
- For least squares with the gradient-noise covariance $\Sigma = \sigma^2 H$ (Assumption 3, derived for a noisy linear teacher in Appendix B), the process is an Ornstein–Uhlenbeck process with an exact stationary Gaussian distribution in phase space (Section 5, Eqs. (7)–(11)).
- With an anisotropic diffusion matrix the stationary distribution is the Gibbs distribution of a modified loss $\Psi$ rather than of the training loss, and the stationary solution is in broken detailed balance: a non-zero stationary probability current $J$ drives oscillations in phase space (Section 6, Eqs. (12)–(14)).
- Under a quadratic loss at the end of training (Assumption 4), the modified loss has curvature $H^{-1}(H+\lambda I)$: it is isotropic in the column space of $H$ when $\lambda \approx 0$, which predicts that the trajectory explores directions of very different curvature equally. On a pre-trained ResNet-18 with batch normalization, resumed on ImageNet, the projected trajectory covers the top and bottom Hessian eigendirections equally while the loss contours are strongly anisotropic (Section 7, Figure 4); the velocity is regularized by the inverse Hessian (Figure 5).
- The expected squared norm of the step at the stationary distribution is $\frac{\eta^2}{B(1-\beta^2)}\sigma^2\operatorname{tr}(H)$ (Eq. (18), Appendix G.1), with $\beta$ the momentum parameter; the measured squared norm of the step-to-step displacement at the end of resumed runs at various learning rates, batch sizes and momenta matches this prediction once $\sigma^2\operatorname{tr}(H)$ is estimated once from a resumed run of the source's own (Section 8, Figure 7).
- The diffusion exponent of the global displacement depends on the damping ratio of the velocity oscillators: a larger learning rate underdamps the oscillations and *slows* global transport, the batch size acts non-monotonically (Section 8, Figure 7).

## Limits

- The theory is exact only for least squares; for a network it rests on Assumption 4 (a quadratic loss at the end of training), which the source itself calls strong, and the positive semidefiniteness of $H$ is at odds with the negative eigenvalues measured at trained points, which the source leaves to further analysis (Appendix C).
- The Gaussian batch-gradient error (Assumption 1) is the classical central limit theorem, whose conditions are not exactly met by SGD; the source discusses the objection that the noise is heavy-tailed (Appendix A) and maintains the assumption, modelling discretization and stochasticity simultaneously to avoid the criticism that the SDE limit takes the step size to zero.
- The checks on a network are qualitative or one-constant: the isotropy of the trajectory is read off a two-dimensional projection, and the speed prediction is tested after estimating $\sigma^2\operatorname{tr}(H)$ from one run, so it tests the dependence on the hyperparameters rather than the value.
- The covariance structure $\Sigma = \sigma^2 H$ is derived only for a noisy linear teacher; for a deep network the source refers to the discussion in the appendix of Jastrzębski et al. (2017). The wiki records separate empirical work on the gradient–Hessian alignment ([[Top-Hessian subspace holds almost all of the gradient at a trained point]]) that the source does not cite here.
