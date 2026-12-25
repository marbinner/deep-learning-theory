---
type: assumption
summary: "The network sees the input only through the product with its first weight matrix, which has fewer rows than the input has coordinates and has full rank at the start."
axis: architecture
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-25"
about: ["[[Information exponent]]"]
review: draft
---

The network is $f(x;\theta)=F(Wx;\vartheta)$. The weight matrix $W=W^{(1)}\in\mathbb{R}^{m\times d}$ of its first layer has $m<d$ rows, the weight vectors through which the network reads the input. They are linearly independent at the start. $F$ is any function, with any further parameters $\vartheta$ and of any depth and wiring. The parameters are $\theta=(W,\vartheta)$.

> [!notation]
> - $\vartheta$ — all other parameters.
> - $F$ — the rest of the network, as a function of what the first layer computes.

## Remarks

- Biases of the first layer are allowed: they belong to $\vartheta$. A connection that carries the input past the first layer is not.
