---
type: paper
title: "A Complete Recipe for Stochastic Gradient MCMC"
authors: [Yi-An Ma, Tianqi Chen, Emily B. Fox]
year: 2015
venue: "Advances in Neural Information Processing Systems 28 (NeurIPS 2015)"
arxiv: "1506.04696"
summary: Gives a recipe for continuous-time stochastic processes with a specified stationary distribution, proves that every such process has its form, and casts stochastic gradient Langevin dynamics as an instance.
review: draft
---

## What it shows

- A stochastic differential equation with drift written in terms of a positive semidefinite diffusion matrix and a skew-symmetric curl matrix leaves the target density proportional to the exponential of the negative potential invariant; if the diffusion matrix is positive definite, or the process is ergodic, the stationary distribution is unique (Theorem 1).
- Every continuous Markov process with the target as its stationary distribution, under an integrability condition on its drift, can be written in that form, so the recipe is complete (Theorem 2).
- Stochastic gradient Langevin dynamics is the case with no curl term and a constant diffusion matrix, and its finite-step-size version is biased, with the bias vanishing as the step size goes to zero (Section 2.3 and Section 3.1).
- A sampler whose state-dependent preconditioner is inserted without the correction term of the recipe has the wrong stationary distribution, which the paper demonstrates on a synthetic distribution (Section 3.2 and Section 4.1).

## Limits

- The stationarity result is about the continuous-time process. The discretized algorithm is biased at a finite step size, and the paper does not give a rate at which the bias vanishes.
- The completeness result is for continuous Markov processes without jumps; jump processes are outside it.
- The experiments are on one- and two-dimensional synthetic distributions and on latent Dirichlet allocation; the paper does not test the recipe on a neural network.
