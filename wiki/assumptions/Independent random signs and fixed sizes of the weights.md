---
type: assumption
summary: "At the start the signs of all weights of a two-layer network are independent and equally likely, and the size of a weight depends only on whether it is an output weight and on its input coordinate."
axis: initialization
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Learning order from the data distribution]]"]
review: draft
---

A unit of a two-layer network without biases has an output weight $a$ and input weights $w_1,\dots,w_d$. At the start all their signs are independent and equally likely to be positive or negative. The sizes are fixed numbers, the same for every unit: $\lvert a\rvert=a_0\ge0$ and $\lvert w_j\rvert=u_j>0$.

> [!notation]
> - $a$ — the output weight of a unit, and $w_j$ its weight on the input coordinate $j$.
> - $a_0$ — the size of the output weights at the start.
> - $u_j$ — the size of the input weights on coordinate $j$ at the start.

## Remarks

- The output of an infinitely wide network of such units is zero at the start.
- The case $a_0=u_j=1$ has the same signs as [[Random sign initialization of the two-layer network]], without its small output scale and its biases.
- Weights drawn from a normal law have sizes that differ between units, so they do not meet this condition. That difference matters for the time that a network needs to learn a product of inputs: [[From Gaussian weights a wide two-layer network learns a product of input directions faster than the inverse square root law by a power of a logarithm]].
