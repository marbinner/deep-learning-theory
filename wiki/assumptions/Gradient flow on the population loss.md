---
type: assumption
summary: "The parameters follow gradient flow on the expected loss over the distribution of the data, so there is neither sampling noise nor a step size."
axis: algorithm
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-25"
about: ["[[Information exponent]]", "[[Gradient flow]]"]
implies: ["[[Gradient flow (definition)]]"]
review: draft
---

The parameters follow [[Gradient flow (definition)|gradient flow]] with the risk in the place of the training objective,

$$\frac{\mathrm{d}\theta_t}{\mathrm{d}t}=-\nabla R(\theta_t),\qquad R(\theta)=\mathbb{E}_{(x,y)\sim\mathcal{D}}\,\ell(f(x;\theta),y),$$

where $\mathcal{D}$ is the distribution of the data and $\ell$ the loss on one example.

## Remarks

- With this condition the data enter only through their distribution. A time $t$ corresponds to $t/\eta$ steps of gradient descent with a small learning rate $\eta$. It is not a number of examples.
- [[Gradient flow on the population cross-entropy]] is the case of the cross-entropy loss. [[Population gradient method]] is a wider condition for the squared loss: it allows this flow, gradient descent on the expected loss, and stochastic gradient descent with fresh examples.
