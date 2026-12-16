---
type: paper
title: "A Diffusion Theory For Deep Learning Dynamics: Stochastic Gradient Descent Exponentially Favors Flat Minima"
authors: [Zeke Xie, Issei Sato, Masashi Sugiyama]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2002.03495"
summary: Develops a diffusion approximation for SGD with a Hessian-dependent noise covariance and derives mean escape times that grow exponentially with the loss barrier and with the ratio of batch size to learning rate.
review: draft
---

## What it shows

- Approximates the stochastic gradient noise covariance near minima as the Hessian divided by the batch size, motivated by the observed Fisher information and checked numerically on small networks (Section 2, Eq. (6) and Figure 2).
- States a mean escape time from a loss valley for gradient descent with injected isotropic Gaussian noise (SGLD), exponential in the loss barrier divided by the diffusion strength (Theorem 3.1).
- States a mean escape time from a loss valley for SGD with the Hessian-dependent noise covariance, exponential in the barrier times the batch size over the learning rate, with a combination of the inverse Hessian eigenvalues at the minimum and at the saddle along the escape path (Theorem 3.2).
- Uses the same escape time to relate the stationary probability of a valley to its escape time (Proposition 1), and reports SGD experiments on the Styblinski–Tang function and neural networks on Avila, Banknote Authentication, Cardiotocography and Sensorless Drive Diagnosis where minus the logarithm of the measured escape rate scales with the reciprocal of the source's sharpness scaling (the Hessian rescaling factor), with batch size and with the inverse of the learning rate (Section 4, Figures 4 and 5; the other three datasets are in Appendix D, Figures 10–12; Figure 6 is for SGLD).

## Limits

- The escape-time formula is derived under three assumptions: a second-order Taylor approximation of the loss around critical points, quasi-equilibrium near minima, and a low-temperature (small noise) approximation; the derivation is not a rigorous asymptotic theorem.
- The noise covariance equal to the Hessian divided by the batch size is an approximation near critical points; the paper reports a high correlation on trained small networks and an experiment on another dataset, not a general identity for deep networks.
- The paper assumes a single most probable escape path and non-degenerate critical points for its closed form, and its experiments measure escape from valleys on small networks and test functions rather than proving which minimum training reaches in a large network.
