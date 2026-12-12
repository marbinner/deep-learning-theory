---
type: assumption
summary: The embedding, scoring and activation functions of the transformer are computable by a Turing machine whose space is logarithmic in the input length.
axis: architecture
source: "[[merrill2023parallelism]]"
locator: "Definition 6"
review: draft
---

The embedding, scoring and activation functions of the transformer are computed by a Turing machine that uses a space logarithmic in the input length, and each takes and returns a number of bits at most logarithmic in the input length. This is the source's `p`-precision condition at `p` of order the logarithm of the input length: a `k`-ary function is `p`-precision when its inputs and its output have at most `p` bits and it is computed by a `p`-space-bounded Turing machine (Definition 6), and the transformer's position embedding, scoring and activation functions are required to meet it (Section 4.5).

```quote
A $k$-ary function $f:x_{1},\ldots,x_{k}\mapsto y$ is $p$-precision if $x_{1},\ldots,x_{k},y\in\{0,1\}^{*}$ have size at most $p$ bits, and $f$ can be computed by a $p$-space-bounded Turing machine.
```

## Remarks

- The condition is on the functions themselves, not on the values they compute; it sits beside [[Bounded-precision state]], which bounds the bits of every value. Together they are the source's log-precision transformer.
- A function of a constant number of values of logarithmic size is itself of logarithmic size, so a bounded-precision arithmetic operation meets the condition; the source uses this to argue that practical bounded-precision transformers are a special case (Section 4.5).
