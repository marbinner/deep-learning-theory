---
type: paper
title: "Stochastic Gradient Descent as Approximate Bayesian Inference"
authors: [Stephan Mandt, Matthew D. Hoffman, David M. Blei]
year: 2017
venue: "Journal of Machine Learning Research, 18(134):1-35"
arxiv: "1704.04289"
summary: Approximates constant-step-size SGD by an Ornstein-Uhlenbeck process, derives its Gaussian stationary distribution, and tunes the learning rate and preconditioner to make that distribution close to a Bayesian posterior.
review: draft
---

## What it shows

- Under four assumptions — Gaussian gradient noise, a noise covariance that is constant near the optimum, a continuous-time limit, and a quadratic loss around the optimum — constant-step-size SGD is an Ornstein–Uhlenbeck process whose stationary distribution is Gaussian, with a covariance that solves an algebraic equation in the Hessian at the optimum and the noise covariance (Section 3.2, Equations 11–13).
- The stationary covariance is proportional to the learning rate and inversely proportional to the Hessian and the minibatch size (Section 3.2).
- The learning rate that minimizes the Kullback–Leibler divergence from that stationary distribution to a Gaussian posterior is proportional to the minibatch size over the training-set size and to the dimension over the trace of the noise covariance, and the optimal full preconditioner is proportional to the inverse noise covariance (Section 4.1, Theorems 1 and 2).
- With that full preconditioner, the stationary distribution is exactly the Gaussian posterior within the quadratic approximation (Section 4.1, Corollary 4).
- Momentum only rescales the stationary covariance, by the damping coefficient, and so can also be used for approximate posterior sampling (Section 4.3).
- Reports experiments on linear and logistic regression in which the empirical covariance of the iterates matches the prediction, and in which the stationary distribution of constant SGD is close to the posterior at the tuned parameters (Section 7.1).

## Limits

- The stationary distribution is derived from an approximation: the noise is taken to be Gaussian, its covariance constant, the discrete iteration replaced by a stochastic differential equation, and the loss quadratic near the optimum. The paper verifies the approximation empirically but does not prove it for a finite-step method or a non-quadratic loss (Section 3.2, Section 7).
- The posterior is Gaussian in the same quadratic approximation; the paper does not claim that the stationary distribution of constant SGD is the posterior of a network.
- The results are about the stationary distribution approached as time grows at fixed learning rate, not about the parameters after a fixed number of steps.
