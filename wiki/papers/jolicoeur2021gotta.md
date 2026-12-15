---
type: paper
title: "Gotta Go Fast When Generating Data with Score-Based Models"
authors: [Alexia Jolicoeur-Martineau, Ke Li, Rémi Piché-Taillefer, Tal Kachman, Ioannis Mitliagkas]
year: 2021
venue: "arXiv preprint"
arxiv: "2105.14080"
summary: "An adaptive step size SDE solver for score-based generative models, with per-sample step sizes and a scaled l2 error criterion, that generates data 2 to 10 times faster than Euler-Maruyama with better or equal sample quality."
review: draft
---

## What it shows

- Replacing the fixed step size Euler-Maruyama solver by an adaptive step size SDE solver, built piece by piece for score-based models: a scaled $\ell_2$ error criterion over dimensions, two score evaluations per step of which one is shared with the Euler-Maruyama step and the proposal is taken from the higher-order one (extrapolation), and per-sample step sizes within a mini-batch (Section 3).
- On CIFAR-10 (32x32), LSUN-Church and FFHQ (256x256), the abstract reports the solver generates data 2 to 10 times faster than the Euler-Maruyama baseline of Song et al. at better or equal sample quality and requires no step size tuning; the removal of schedule tuning is stated in Section 5. In the experiments the solver is always immensely preferable at high resolution and for VP models, while the FID advantage on CIFAR-10 is less obvious and, for VE models on CIFAR-10, the FID is better only at NFE sufficiently large (270); the conclusion states a 2 to 5$\times$ budget reduction, and the limitations section notes the relative tolerance still has to be chosen (Abstract, Sections 4.1, 5, 6).
- High-order off-the-shelf SDE solvers were 6 to 8 times slower in the source's preliminary tests (Section 3.1.1, Appendix A), and the $\ell_\infty$ error criterion slows generation considerably, because a single channel of a single pixel with a large local error reduces the step size for all pixels (Section 3.1.3, Appendix B).

## Limits

- The adaptive solver is tailored to the score-based sampling problem: the source finds that naively replacing the Euler-Maruyama solver by other off-the-shelf SDE solvers fares poorly, with low-quality samples or a slower run than Euler-Maruyama (Section 1).
- The step size is adapted by a local error estimate between a low-order and a high-order method, not by a bound on the score error; the solver's error tolerance is a free hyperparameter, the source tests five values on every model and recommends 0.01 for precise results and 0.05 for fast results (Sections 3.1.2, 4, 5).
- The quality of the samples is measured by Fréchet Inception Distance and Inception Score on the datasets of the experiments; the source reports no guarantee in a distributional metric such as total variation or Wasserstein.