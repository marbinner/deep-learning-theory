---
type: paper
title: "Flow Matching Guide and Code"
authors: [Yaron Lipman, Marton Havasi, Peter Holderrieth, Neta Shaul, Matt Le, Brian Karrer, Ricky T. Q. Chen, David Lopez-Paz, Heli Ben-Hamu, Itai Gat]
year: 2024
venue: "arXiv preprint"
arxiv: "2412.06264"
summary: "A self-contained survey of flow matching: the continuity equation and the marginalization trick, the flow matching loss, optimal-transport and affine conditional flows, the relation to diffusion models, and Generator Matching."
review: draft
---

## What it shows

- A velocity field generates a probability path exactly when the pair satisfies the continuity equation (Theorem 2, mass conservation), and a flow is equivalent to its velocity field (Section 3.4).
- Under regularity assumptions (Assumption 1: conditional densities and vector fields continuously differentiable, the conditioning variable with bounded support, the marginal density positive) and conditional integrability, the marginal velocity of conditional vector fields generates the marginal probability path for all $t\in[0,1)$ (Theorem 3, the marginalization trick).
- The gradients of the flow matching loss and the conditional flow matching loss coincide when the loss is a Bregman divergence (Theorem 4), and the minimizer of the conditional loss is the marginal velocity.
- The linear conditional flow minimizes a bound of the kinetic energy among all conditional flows, and for a target that is a point mass it is the exact solution of the dynamic optimal transport problem (Theorem 5); affine conditional flows with independent coupling generate interpolating paths under bounded-support and moment conditions (Theorem 6).
- Diffusion models are a special case: a forward process with affine drift gives Gaussian probability paths, and denoising score matching is the flow matching loss with the $x_0$-prediction parameterization (Section 10).
- Generator Matching extends the framework to arbitrary state spaces and continuous-time Markov processes, with the same conditional-gradient equivalence (Theorem 20).

## Limits

- The survey states the theorems with the regularity assumptions they need and re-derives them: Theorem 2 is a rephrasing of the Mass Conservation Formula of Villani and others (2009), and the proofs are in the survey itself, next to each theorem and in Appendix A, as well as in the papers the results come from.
- It treats the general state-space case informally: Theorem 17 assumes that the generator of a process generates its marginals, which the authors say is unproved in general (Section 8.3.1).
- The experiments and code examples are for the flow-matching library, not a benchmark of the theory.