---
type: paper
title: "First Exit Time Analysis of Stochastic Gradient Descent Under Heavy-Tailed Gradient Noise"
authors: [Thanh Huy Nguyen, Umut Şimşekli, Mert Gürbüzbalaban, Gaël Richard]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1906.09069"
summary: Derives explicit step-size conditions under which the first exit time distribution of discretized gradient descent with Gaussian and stable Lévy noise is close to that of its continuous-time limit.
review: draft
---

## What it shows

- Models SGD as an Euler discretization of a stochastic differential equation with both isotropic Brownian noise and `\alpha`-stable Lévy noise with independent identically distributed components, and defines first exit times from a neighbourhood of a local minimum for the continuous and discrete processes (Section 1 and Section 3).
- Under Hölder and dissipative conditions on the objective and an explicit upper bound on the step size that depends on the time horizon, the probability of not having exited by a fixed time is within a bounded error of the corresponding probability for the continuous process (Theorem 2, Section 3).
- The step-size bound becomes stricter as the number of steps grows; the authors note that a naive strong-convergence argument would require exponentially small step sizes in the number of steps (Section 4).
- Reports simulations on a quadratic objective and on small fully connected networks trained on MNIST that show the error in first exit time increasing with the step size (Section 5).

## Limits

- The Gaussian coefficient is a scalar $\sigma$ and the Lévy components are independent and identically distributed; this is not a general anisotropic covariance (Section 1, equations (6)–(7)).
- The result bounds the exit-time probability at a fixed finite time for a finite set of steps, with a step-size condition that depends on that time; it does not cover the exponentially long time scales of escape from a local minimum (Theorem 2 and Section 4).
- The theorem requires a positive Brownian component $\sigma>0$ for its Girsanov change of measure, and assumes existence and uniqueness of the continuous SDE (Assumptions A1–A2).
