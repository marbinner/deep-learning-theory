---
type: paper
title: "Implicit Bias of SGD for Diagonal Linear Networks: a Provable Benefit of Stochasticity"
authors: [Scott Pesme, Loucas Pillaud-Vivien, Nicolas Flammarion]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021), pp. 29218-29230"
arxiv: "2106.09524"
summary: Stochastic gradient flow over a diagonal linear network converges to the minimum of the hyperbolic entropy at an effective initialization scale that stochasticity shrinks, with high probability.
review: draft
---

## What it shows

- For the two-layer diagonal linear network on a noiseless interpolation problem, stochastic gradient flow with a step size below an explicit bound converges with probability at least $1-p$ to a zero-training-error solution, which is the minimizer of the hyperbolic entropy among the interpolants, at an effective initialization scale that is strictly smaller than the initialization scale (Theorem 1, Section 3). The effective scale is random and set by the integral of the training loss along the trajectory: the slower the loss converges, the sparser the selected solution.
- The iterates follow a stochastic continuous mirror descent with a time-varying potential (Proposition 1, Section 4.1), and integrating that equation still yields the KKT conditions of the implicit minimisation problem; the structure of the SGD noise, belonging to the span of the inputs, is what the source says is crucial in order to obtain that problem, and isotropic noise would not give it.
- The loss integral is of order the $\ell_1$ norm of the minimum $\ell_1$-norm interpolant times the logarithm of that norm over the square of the initialization scale, for small initialization (Proposition 3, Section 4.2), and under a boundedness condition the ratio of the effective initialization scale to the initialization scale decays as a power of the initialization scale (Eq. (8)).
- Convergence of the iterates is proved with high probability, not assumed as in earlier works on the model (Section 3, "Convergence and proof sketch").
- In sparse regression with $n=40$, $d=100$ and a 5-sparse target (Section 5), SGD converges to a solution with better validation loss than gradient descent; gradient descent initialized at the effective scale of an SGD run converges to the same solution as that SGD run (Figure 4).

## Limits

The result is for the continuous-time stochastic gradient flow whose diffusion is matched to the covariance of SGD with batch size one; the step size must be below an explicit bound that involves the unknown $\ell_1$ norm of the minimum $\ell_1$-norm interpolant (Section 3, "Step size"). The statement of Theorem 1 is for initialization vectors $w_{0,\pm}$ with positive entries, and the bound on the loss integral of Proposition 3 is stated for the uniform initialization, both halves of the parameters starting at the same scale on every coordinate; the power-law decay of the effective scale needs a boundedness condition stated only in the appendix (Section 4.2). In the kernel regime the paper expects the loss integral to vanish and the two flows to select the same solution, but this is observed experimentally and not proved (Section 3, "Kernel regime"). The experiments are simulations on synthetic sparse regression, not trained networks.
