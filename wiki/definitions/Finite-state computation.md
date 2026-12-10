---
type: definition
kind: property
summary: A model computes in finite state when the number of configurations its state can take is bounded by a constant that does not grow with the input length.
about: "[[Computational power of recurrent networks]]"
review: draft
---

A model computes **in finite state** when, as the input length grows, the number of values its internal state can take stays bounded by a constant independent of the length. Such a model is equivalent, in the languages it accepts, to a finite automaton: it has no memory that grows with the input.

## Remarks

The property is the case of constant *state complexity* in [[merrill2019sequential]] (Definitions 2.4 to 2.6). The paper shows that a simple recurrent network has at most $2^{k}$ configurations for $k$ units, so it computes in finite state (Theorem 3.1), and that this is exactly the class of regular languages (Theorem 3.2). A model whose state can take a number of values that grows with the input length does not compute in finite state.
