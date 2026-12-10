---
type: assumption
summary: The network reads the whole input into its state and then computes for as many steps as the simulated machine needs, with no bound on that number.
axis: regime
source: "[[weiss2018practical]]"
locator: "Section 1"
review: draft
---

The network may take a number of computation steps that is not bounded by a constant or by the length of the input. It reads the whole input into its state and then runs for as long as the computation it simulates needs, so the time after the input has been consumed is unbounded.

```quote
these constructions (a) assume reading the entire input into the RNN state and only then performing the computation, using unbounded time; and (b) rely on having infinite precision in the network states.
```

## Remarks

The condition is on the time of the computation, not on how the parameters are found. It is what separates the classical Turing-completeness construction from the input-bound, real-time networks of [[merrill2019sequential]] and [[weiss2018practical]], which read one symbol per step and answer after the last one (Section 2 of [[merrill2019sequential]]).
