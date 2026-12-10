---
type: definition
kind: quantity
summary: The largest number of patterns that an associative memory stores and reliably retrieves, each with a basin of attraction around it.
source: "[[krotov2016dense]]"
locator: "Section 2"
review: draft
---

The **storage capacity** of an associative memory is the largest number of memory patterns that the network stores and reliably retrieves: every stored pattern has a single fixed point of the dynamics in a sphere around it, the spheres of different patterns are disjoint, and a point inside the sphere converges to that fixed point, which need not be the pattern itself. It is a number of patterns, not a rate, and it is read against the number of units or the dimension of the state, so that a capacity of order $d$ and one of a power of $d$ are different regimes of the same model.

```quote
There has been a large amount of work in the community of statistical physicists investigating the capacity of this model, which is the maximal number of memories that the network can store and reliably retrieve.
```

## Remarks

- The source states the notion for the binary Hopfield network, and the same reading applies to its dense and continuous variants: [[ramsauer2021hopfield]] define a pattern as stored when it has a single fixed point to which all points of a sphere around it converge, and use that definition in its capacity theorem.
- The capacity depends on the tolerated retrieval error: a network that must recover every pattern exactly holds fewer of them than one that may fail on a small fraction, and the two counts differ by logarithmic factors in the number of units ([[krotov2016dense]], Section 2).
- The quantity is measured in the setting of the memory, not learnt from a task: it counts the patterns the weights hold, so the target, the loss and the optimizer play no part in it.
