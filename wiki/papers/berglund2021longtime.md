---
type: paper
title: "Long-time dynamics of stochastic differential equations"
authors: [Nils Berglund]
year: 2021
venue: "arXiv preprint"
arxiv: "2106.12998"
summary: Lecture notes that build stochastic calculus from Brownian motion to Itô's formula, diffusions, the generator, Kolmogorov's equations and the Fokker–Planck equation, and then use them for invariant measures and large deviations.
review: draft
---

The notes were prepared for the summer school "From kinetic equations to statistical mechanics" at the Henri Lebesgue Center in Saint Jean de Monts, June 28 to July 2, 2021. They are 88 pages and are posted on arXiv only; no journal version is recorded.

## What it shows

- **Brownian motion and its paths.** Standard Brownian motion is defined by independent stationary Gaussian increments from zero, and such a process with continuous paths exists; its paths are almost surely nowhere differentiable (Section 1.1).
- **Itô's integral and Itô's formula.** The Itô integral is defined on elementary adapted integrands and extended by the Itô isometry. For a process that is the sum of a drift integral and an Itô integral, and a function that is continuously differentiable in time and twice continuously differentiable in the state, Itô's formula gives the differential of the function, with a second-order term in the diffusion coefficient that ordinary calculus does not have (Section 1.2).
- **Diffusions, their generator and Dynkin's formula.** A time-homogeneous Itô diffusion is the solution of a stochastic differential equation with a drift and a diffusion coefficient; its generator is the second-order differential operator built from the two, and Dynkin's formula expresses the expectation of a function of the process at a stopping time through the integral of the generator applied to that function (Sections 1.3.1 to 1.3.3).
- **Kolmogorov's equations and the Fokker–Planck equation.** The backward equation evolves a function of the initial state by the generator; the forward equation, and the Fokker–Planck equation for the marginal density, evolve the density by the adjoint of the generator. A density annihilated by the adjoint is stationary (Section 1.3.4).

## Limits

- The notes are a set of lecture notes, not a refereed monograph, and they say so; the proof of the existence and uniqueness theorem for strong solutions of an SDE is omitted (Section 1.2.3).
- The theory is developed in finite-dimensional Euclidean space, with the existence and uniqueness theorem stated under a global Lipschitz and a bounded-growth condition on the drift and the diffusion coefficient (Sections 1.2.3 and 1.3).
- The treatment of the Fokker–Planck equation assumes that the transition density exists and is smooth; the notes state the equation under that assumption rather than proving when it holds (Section 1.3.4).
- The examples and exercises are drawn from statistical mechanics and from finance, not from machine learning: the notes contain no mention of a neural network or of stochastic gradient descent.
