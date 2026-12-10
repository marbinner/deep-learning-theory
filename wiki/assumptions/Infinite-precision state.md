---
type: assumption
summary: The state of the network holds arbitrary-precision real numbers, so a cell is not limited to a fixed number of bits.
axis: architecture
source: "[[weiss2018practical]]"
locator: "Abstract"
review: draft
---

The state of the network is not limited to a fixed number of bits: each cell can hold a real number to arbitrary precision, so a value can encode an unbounded amount of information. This is the *infinite precision* assumption of the classical Turing-completeness construction.

```quote
While Recurrent Neural Networks (RNNs) are famously known to be Turing complete, this relies on infinite precision in the states and unbounded computation time.
```

## Remarks

The condition is on the representation of the state, not on the weights: the classical construction also uses rational weights, which are exact. It is the opposite of [[Bounded-precision state]], under which the asymptotic characterizations of [[merrill2019sequential]] hold. The source says the construction of Siegelmann (1999) implements a binary stack by the operation `g <- g/4 + 1/4`, which allows roughly 15 zeros before a 32-bit floating-point state reaches its limit (Section 1).
