---
type: assumption
summary: "The values of a state space model carry a fixed number of fractional bits, independent of the input length, with no bound on the integer bits."
axis: architecture
source: "[[sarrof2024expressive]]"
locator: "Section 2.1, Finite Precision Assumption"
review: draft
---

At every position, the values of a [[state space model layer]] — the state, the gate, the increment and the output — are represented with an unbounded number of integer bits but a fixed number of fractional bits, a number that does not depend on the length of the input. The arithmetic is therefore exact in its integer part and rounded in its fractional part, and the rounding does not become finer as the sequence grows.

```quote
Formally, we adopt the finite precision notion used by Weiss et al. (2018) in a study of the expressive power of traditional RNNs:
[...]
We allow an unbounded number of integer bits, but only $p$ fractional bits, independent of the length of the input.
```

## Remarks

- This is not the same as [[bounded-precision state]], which allows a number of bits logarithmic in the input length; here the integer part may hold an unbounded count, which the counting constructions of the source use.
- The source writes the number of fractional bits as `p`, which is the number of trainable parameters in this wiki; this note does not give it a symbol.
- The source says that this notion is the one Weiss et al. 2018 use for recurrent networks (Section 2.1 and Appendix E).
- The condition fixes the datatype of the computation, not its algorithm: the constructions are allowed any number of parameters and any run time.
