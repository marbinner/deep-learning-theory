---
type: paper
title: "Non-asymptotic dynamical mean field theory of Langevin algorithms in the spiked matrix model"
authors: [Yuchen Chen, George Giapitzakis, Yandi Shen]
year: 2026
venue: arXiv preprint
arxiv: "2612.23526"
summary: "Follows noisy gradient descent on one fixed spiked matrix from a random start through its escape and for a polynomial number of steps, where the usual limit equations see no signal at any fixed time."
review: draft
---

## What it shows

- Studies Langevin dynamics in discrete time on one fixed noisy matrix with a planted vector, from a random start and with a soft constraint on the length (Section 1).
- The limit equations at a fixed time have no overlap with the planted vector at any time, because the overlap of a random start vanishes with the dimension (Section 1).
- Above a critical signal and a critical inverse temperature, and for a small enough step size, the overlap reaches a constant after a number of steps of at most the order of the logarithm of the dimension. From there the overlap and the length approach explicit values at an exponential rate. They stay near them for a number of steps up to the tenth power of the dimension, with an error of nearly the inverse root of the dimension (Theorem 1.1).

## Limits

- The time of the escape is bounded from above. Its law is not described.
- The matrix enters the loss only through a quadratic form in the weights. So each step applies it to the weights as a linear map, and its spectrum gives the equations.
