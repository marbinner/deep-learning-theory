---
type: paper
title: "When Parameter Gradient Flows Close in Representation Space"
authors: [Shengye Tao]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.27474"
summary: Classifies the initializations from which gradient flow on wide two-layer linear factors gives the product matrix an equation of its own for every loss, and shows that a random initialization almost never has it.
review: draft
---

## What it shows

- For two factors with a width above both the input and the output dimension and with full row rank, the product matrix has an equation of its own, the same for every twice continuously differentiable loss, in exactly two families of initializations (Theorem 3.1).
- In both families the equation is the one that a narrower network with a scalar imbalance already has, so they give no new motions of the product matrix (Proposition 3.10).
- An initialization with a joint density has the property with probability zero, unless the product matrix is a single number, in which case it has it with probability one (Corollary 3.11).
- Under regularity conditions on the function and on the Lie algebra of its gradients, the property for trajectories from one fixed start is equivalent to the metric being a function of the value and of local conservation laws (Theorem 4.2).
- Take a smooth curve of parameters whose velocity is at each time a combination of the gradients of the represented functions, with smooth coefficients. If its image under these functions is a regular embedded compact arc that can be extended a little, the curve is a path of gradient flow on one smooth loss of the represented functions (Lemma 2.3). If the parameters themselves are the represented functions, every smooth embedded arc of this kind is a path of gradient flow.
- Testing with linear losses only does not detect a failure near a regular point (Proposition 6.1). In an example with three parameters, the squared losses with one fixed readout and a varying target already detect it (Corollary 6.4).

## Limits

The paper is a preprint by a single author, who writes that its arguments, code and text were developed with AI assistance and that the checks made "do not constitute verification by human experts" (Section 8). The classification needs both factors to have full row rank and says nothing about factors that do not. It is about exact closure under gradient flow for all losses at once: the author states that it says nothing on approximate closure, on a single loss, on stochastic training or on discrete time (Remark 3.12 and Section 8).
