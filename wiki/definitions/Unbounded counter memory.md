---
type: definition
kind: property
summary: A model has unbounded counter memory when the number of values a component of its state can take grows without bound as the input length grows.
about: "[[Computational power of recurrent networks]]"
review: draft
---

A model has **unbounded counter memory** when a component of its state can take a number of values that grows without bound with the input length, so that the component can hold a count that is not limited by a constant. The count may be stored in one dimension, as in the cell state of an LSTM, or across several.

## Remarks

The property is what [[merrill2019sequential]] measures as state complexity: an LSTM cell state with $k$ cells has state complexity $O(n^{k})$ in the input length (Theorem 3.3), whereas the state of a simple recurrent network has a constant number of configurations (Theorem 3.1). A model with unbounded counter memory can recognize some languages that no finite automaton recognizes, such as the two-block counting language ([[weiss2018practical]], Sections 3 and 4).
