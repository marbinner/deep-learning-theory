---
type: assumption
summary: The number of transformer layers is fixed while the input length grows without bound, so the depth does not grow with the sequence.
axis: regime
source: "[[merrill2023parallelism]]"
locator: "Definition 12"
review: draft
---

The number of layers of the transformer is a constant that does not depend on the length of the input: the same depth is used at every length, and the input length grows without bound. The result is therefore about one transformer of fixed depth, applied at every input length, and not about a depth that grows with the sequence.

```quote
We will use $n$ to denote the length of $w$, and take the transformer's depth $d$ to be fixed w.r.t. $n$.
```

## Remarks

- The condition is on the regime, not on the architecture: it fixes how the depth is scaled as the input length grows, and says nothing about the width, the attention mechanism or the precision, which other conditions fix.
- It is the regime under which the circuit bounds of [[merrill2023parallelism]] and [[hao2022formal]] are stated: a constant-depth circuit family is what a fixed-depth transformer is compared with.
- It is not the same as [[Depth to infinity]], which takes the number of layers to grow without bound, nor [[Asymptotic depth]], which asks that the depth be past a transient.
