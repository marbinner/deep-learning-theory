---
type: assumption
summary: The training inputs are finitely many real numbers, and every label is zero.
axis: [data, target]
source: "[[gess2026large]]"
locator: "Section 1.2"
implies: ["[[One-dimensional inputs]]"]
review: draft
---

The training inputs $x_1,\dots,x_n$ are real numbers, and every label is $y_i=0$. The network then has to learn the function zero.

```quote
For a training dataset, we consider a set $\{s_{i},1\leq i\leq m\}$, all equipped with label $y_{i}=0$, and sampled with potentially different probabilities $p_{i}$.
```

## Remarks

- With labels zero every input agrees with every other one: a predictor that is zero at one input other than 0, and linear, is zero at all of them. What is left to study is which of the many parameter vectors with output zero training reaches.
- The source writes the inputs as `s_i` and their number as `m`.
