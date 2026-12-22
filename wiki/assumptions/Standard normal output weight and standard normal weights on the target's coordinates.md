---
type: assumption
summary: "At the start all weights of a two-layer network are independent, the output weights and the input weights on the coordinates of the target are standard normal, and the other input weights are symmetric with variance one."
axis: initialization
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Learning order from the data distribution]]"]
review: draft
---

A unit of a two-layer network without biases has an output weight $a$ and input weights $w_1,\dots,w_d$. At the start they are all independent, within a unit and between units. The output weight and the input weights on those coordinates on which the target depends are standard normal. Each of the other input weights has a law that is symmetric around zero, with variance one and a fourth moment of at most $C_4$.

> [!notation]
> - $a$ — the output weight of a unit, and $w_j$ its weight on the input coordinate $j$.
> - $C_4$ — a bound on the fourth moments.

## Remarks

- It holds if all weights are standard normal, and also if the weights on the other coordinates are random signs.
