---
type: paper
title: "Restoration-Degradation Beyond Linear Diffusions: A Non-Asymptotic Analysis For DDIM-Type Samplers"
authors: [Sitan Chen, Giannis Daras, Alexandros G. Dimakis]
year: 2023
venue: "International Conference on Machine Learning (ICML) 2023"
arxiv: "2303.03384"
summary: "The first non-asymptotic convergence bounds for deterministic DDIM-type samplers of diffusion models beyond linear diffusions, polynomial in the dimension and the accuracy, under smoothness assumptions on the data."
review: draft
---

## What it shows

- A restoration–degradation interpretation of one step of the probability flow ODE: a restoration step that runs gradient ascent on the conditional log-likelihood at an infinitesimally previous time, then a degradation step that runs the forward process with noise pointing back towards the current iterate; this extends DDIM to general, non-linear forward processes (Sections 1, 3).
- Non-asymptotic convergence bounds for DDIM-type samplers: the Kullback–Leibler divergence of the sampler's law from the data is at most $\varepsilon$ provided the step size and its inverse are polynomially small in the dimension and the other problem parameters, under mild smoothness assumptions on the data distribution that allow the data to be arbitrarily non-log-concave (Theorem 4.1, Theorem 1.2).
- The same bounds for the Euler discretization of the probability flow ODE, which the source calls the first non-asymptotic analysis of that sampler (Theorem 1.2), and a variance-preserving sampler for unsupervised image restoration with a pre-trained diffusion prior (Section 5).

> [!notation]
> - $\varepsilon$ — the target accuracy on the Kullback–Leibler divergence of the sampler's law from the data, the quantity the bounds hold under.

## Limits

- The bounds are in Kullback–Leibler divergence, with the total variation following by Pinsker's inequality (Corollary 4.2); the constants are polynomially bounded in the Lipschitz constants of the forward process and the score, the dimension and $1/\varepsilon$, and the source does not make them explicit.
- The analysis needs higher-order smoothness of the noised data distribution (the second half of Part 6 of Assumption 1), which the source says is essential to its ODE argument because third-order derivatives of the log-density arise in the time derivative of the Fisher information (Section 4.2, Remark after Assumption 1).
- [[li2024sharp]] reports of it that its guarantees "fell short of providing concrete polynomial dependency" in the dimension and the accuracy, suffered an exponential dependency in the Lipschitz constant of the score, and relied on exact score estimates; the paper's own Remark 2 after Theorem 4.1 argues that its constants scale polynomially in the dimension and in the Lipschitz constant of the score (Section 4.2).