---
type: assumption
axis: initialization
summary: The state of the associative memory starts at one of the stored patterns, so that the stability of that pattern can be tested.
source: "[[krotov2016dense]]"
locator: "Section 2"
review: draft
---

The state $s$ of a [[Hopfield network (definition)|Hopfield network]] starts at one of the stored memory patterns, and the question that the capacity calculation answers is whether the network stays there under the cross-talk of the other memories. The count of stored patterns is the number for which the pattern is a stable state of the dynamics.

```quote
How many memories can model (4) store and reliably retrieve? Consider the case of random patterns, so that each element of the memories is equal to $\pm 1$ with equal probability. Imagine that the system is initialized in a state equal to one of the memories (pattern number $\mu$). One can derive a stability criterion, i.e. the upper bound on the number of memories such that the network stays in that initial state.
```

## Remarks

- The condition is on the state at the start of the dynamics, not on a parameter initialization: the memories are the weights and are fixed by the definition, and the state is what moves.
- The source uses this start to linearize the problem around a memory: the pattern is stable exactly when no single flip lowers the energy, which is the criterion it evaluates.
