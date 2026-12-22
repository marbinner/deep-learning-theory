---
type: assumption
summary: The training objective has second derivatives that change at most at a bounded rate on every bounded set of parameters, which holds if it has three continuous derivatives.
axis: objective
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Symmetries of the loss landscape]]"]
implies: ["[[The training objective is twice continuously differentiable]]"]
review: draft
---

The training objective $\mathcal{L}$ is twice differentiable on the whole parameter space, and for every bounded set of parameters there is a number $M$ such that any two points $\theta$ and $\theta'$ of the set have

$$\lVert\nabla_\theta^2\mathcal{L}(\theta)-\nabla_\theta^2\mathcal{L}(\theta')\rVert\le M\,\lVert\theta-\theta'\rVert .$$

> [!notation]
> - $M$ — a bound on the rate at which the Hessian changes on a bounded set of parameters.

## Remarks

- It holds if $\mathcal{L}$ has three continuous derivatives. So it holds for a finite sample, or a finite set of possible examples, if the activations, the attention scores and the loss of an example are smooth.
- On a finite sample it excludes networks with ReLU units, whose training objective has kinks.
