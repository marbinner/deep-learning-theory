---
type: paper
title: "Learning time-scales in two-layers neural networks"
authors: [Raphaël Berthier, Andrea Montanari, Kangjie Zhou]
year: 2024
venue: "Foundations of Computational Mathematics"
arxiv: "2303.00055"
doi: "10.1007/s10208-024-09664-9"
summary: "Studies gradient flow of a wide two-layer network with a fast second layer on a target of one input direction, and proposes that the Hermite components of the target are learned one after the other on separate time scales."
review: draft
---

## What it shows

The inputs are standard Gaussian and the target is a function of one direction of the input. The network has input weights on the unit sphere and output weights of order $1/m$. The first layer learns more slowly than the second by a factor $\varepsilon$, which goes to zero after the width and the dimension have gone to infinity.

> [!notation]
> - $\varepsilon$ — the ratio of the time scales of the output weights and the input weights.
> - $q$ — the degree of a Hermite component of the target.
> - $a$ — the output weight of a unit.

- **A scenario.** The components of the target in the Hermite basis are learned in the order of their degree, each on a time scale of its own and in a window much shorter than the time before it (Section 2). The authors derive it by matched expansions, prove it in special cases and give counterexamples for targets or activations with missing components (Sections 5 and 6, Appendix E).
- **Theorem 1.** In a simplified model of the limit, which keeps for each unit its output weight and its overlap with the target's direction, and only the component of degree $q\ge2$, this component is learned at a time of the order of $\varepsilon^{1/(2q)}$. If the law of the units at the start is discrete, almost all of the drop happens in a window that is shorter than this time by a power of $\varepsilon$.
- **Theorem 2.** Projected stochastic gradient descent on fresh examples stays close to the gradient flow if the step size is small enough, with a bound that is exponential in the time.

## Limits

- The full scenario is not proved. Theorem 1 is about the simplified model.
- The inputs are isotropic and the target has one direction. The times are given in order, without constants.
