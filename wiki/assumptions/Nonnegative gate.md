---
type: assumption
summary: "Every entry of the gate of a state space model is at least zero, as exponential and sigmoid parameterizations of the gate give."
axis: architecture
source: "[[sarrof2024expressive]]"
locator: "Section 2.1, Implementation Choices"
review: draft
---

Every entry of the gate $a_t$ of a [[state space model layer]] is at least zero at every position and for every input. The condition is what exponential or sigmoid parameterizations of the gate give, and it holds for Mamba and for every non-time-invariant state space model that the source surveys. The source says that every model it surveyed satisfies either this condition or time invariance (Section 3.2).

```quote
The second one is the sign of the entries of $A(x_{t})$:
[...]
Across all non-time-invariant SSMs surveyed, we find that the gate is always nonnegative (Appendix A):
[...]
due to exponential or sigmoid parameterizations of the gate – this choice turns out to limit expressive capacity (Theorem 3.2).
```

## Remarks

- The condition is on the gate only. It says nothing about the increment, the transform or the readout.
- The source contrasts it with a gate that may be negative: a model that recognizes Parity with one state dimension needs negative or complex gate values and a gate that depends on the input (Section 3.2).
- The results that hold under it are for finite precision as well: see [[Fixed-precision arithmetic]].
