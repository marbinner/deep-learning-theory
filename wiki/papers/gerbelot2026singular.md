---
type: paper
title: "Singular perturbations and hierarchical learning in two-layer neural networks"
authors: [Cédric Gerbelot, Jean-Christophe Mourrat]
year: 2026
venue: "arXiv preprint"
arxiv: "2607.10869"
summary: Proves how long an infinitely wide two-layer network with a fast second layer takes to learn the constant and the linear part of a single-index target, and describes the start of the quadratic part in a simplified system.
review: draft
---

## What it shows

- The setting is an infinitely wide two-layer network that learns a function of one direction of a high-dimensional Gaussian input, by gradient flow on the population loss. The second layer is trained $1/\varepsilon$ times faster than the first. Earlier work by Berthier, Montanari and Zhou had derived the times for the constant and the linear component by a method that is not rigorous. For the higher components it had made a conjecture that leaves out the components learned before (Section 1).
- The constant component is learned by a time of order $\varepsilon \log(1/\varepsilon)$ and the linear one by a time of order $\sqrt{\varepsilon} \log(1/\varepsilon)$, with explicit constants: [[With a fast second layer a two-layer network learns the constant and then the linear part of a single-index target]] (Propositions 3.1 and 3.2, Theorem 3.3).
- In a simplified system, the network then moves on the time scale $\varepsilon^{1/4}$ as if the two learned components were held fixed: [[The parts of a target that a fast-slow two-layer network has learned constrain how it starts on the quadratic part]] (Proposition 3.6). A system in which the learned components are left out behaves differently.
- In simulations a small fraction of the units grows very large when the quadratic component is learned, and the others rearrange so that the learned components are kept (Section 5).

## Limits

- The population loss and gradient flow in the limit of infinite width and dimension. There is no sample size, no step size and no finite width in the theorems. The known bounds justify the limit on these time scales only if the width and the dimension grow exponentially with $1/\varepsilon$ (Section 4).
- The times are proved as upper bounds on the first time at which a precision is reached. The approximation of the trajectory in Theorem 3.3 says more, for times up to a constant times $\sqrt{\varepsilon} \log(1/\varepsilon)$.
- For the quadratic component the paper drops terms from the equations and proves an approximation up to a fixed multiple of $\varepsilon^{1/4}$, or until the weights have grown by a constant factor. It does not prove when, or that, the component is learned.
- All Hermite coefficients of the activation and of the target function are positive.

> [!notation]
> - $\varepsilon$ — the ratio of the training speed of the first layer to that of the second.
