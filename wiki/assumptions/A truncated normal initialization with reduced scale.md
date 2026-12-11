---
type: assumption
axis: initialization
summary: "The weights are initialized from a truncated normal distribution with a reduced standard deviation, to keep the training of a sparse model stable."
source: "[[krajewski2024scaling]]"
locator: "Appendix A, Architecture and Training Setup"
review: draft
---

The weights of the network, and of the experts in it, are drawn before training from a truncated normal distribution whose standard deviation is reduced below the default of the architecture's initializer, as recommended for sparse models by [[fedus2021switch]]. The source gives the scheme and not a number: the reduction is the condition, and the value belongs to its training recipe.

```quote
To improve stability, we initialize weights using the truncated normal distribution with reduced scale, as advised in Fedus et al. (2022).
```

## Remarks

- [[fedus2021switch]] proposes the reduced initialization scale for routed models and reports that it stabilizes their training; the source follows it for dense and routed models alike.
- The source does not give the standard deviation it used, so the condition is the kind of initialization and the direction of the change from the default, not a number.
