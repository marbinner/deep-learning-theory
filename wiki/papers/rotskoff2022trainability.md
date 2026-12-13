---
type: paper
title: "Trainability and Accuracy of Artificial Neural Networks: An Interacting Particle System Approach"
authors: [Grant M. Rotskoff, Eric Vanden-Eijnden]
year: 2022
venue: Communications on Pure and Applied Mathematics 75(9), 1889–1935
arxiv: "1805.00915"
doi: 10.1002/cpa.22074
summary: Derives a law of large numbers and a central limit theorem for the empirical distribution of the neurons of a one-hidden-layer network trained by gradient descent, and quantifies the finite-width error.
review: draft
---

## What it shows

- Represents a one-hidden-layer network as an average of its units and writes its square loss as a functional of the empirical distribution of the parameters.
- Derives a nonlinear Liouville (McKean–Vlasov) equation for the empirical distribution and, in the limit of large width, a Wasserstein gradient flow on the limiting loss (Propositions 3.2 and 3.3).
- Shows that if the limiting distribution converges, it is a minimizer of the limiting loss and the limiting function reaches the target (Propositions 3.4 and 3.5).
- Derives a central limit theorem: the fluctuations of the network around its limit, of order one over the square root of the width, converge to a Gaussian field (Proposition 3.7); they are controlled at all times (Proposition 3.8) and, under conditions, heal to order one over the width at long times (Proposition 3.9); the derivation is formal.
- Treats online SGD, derives a stochastic differential equation with multiplicative noise, and gives conditions on the step size and batch size.
- Illustrates the predictions on the continuous 3-spin model in dimensions up to $d = 25$.

## Limits

The derivations in Sections 3 and 4 are formal asymptotic arguments; the authors write that they are confident that rigorous proofs are achievable but do not give them. The global convergence statement assumes that the limiting distribution converges.