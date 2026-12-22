---
type: assumption
summary: "All weights of a two-layer network start independent: input weights on the target's coordinates are standard normal, output weights all standard normal or all zero, and other input weights symmetric with variance one."
axis: initialization
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Learning order from the data distribution]]"]
review: draft
---

A unit of a two-layer network without biases has an output weight $a$ and input weights $w_1,\dots,w_d$. At the start they are all independent, within a unit and between units. The input weights on those coordinates on which the target depends are standard normal. The output weights are either standard normal in all units or zero in all units. Each of the other input weights has a law that is symmetric around zero, with variance one and a fourth moment of at most $C_4$.

> [!notation]
> - $a$ — the output weight of a unit, and $w_j$ its weight on the input coordinate $j$.
> - $C_4$ — a bound on the fourth moments.

## Remarks

- It holds if all weights are standard normal, and also if the weights on the other coordinates are random signs.
- The output of an infinitely wide network of such units is zero at the start.
