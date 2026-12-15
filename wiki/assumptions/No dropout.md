---
type: assumption
aliases: [Without dropout, Dropout disabled]
summary: Training uses no dropout — no unit is omitted during a training pass.
axis: algorithm
source: "[[hestness2017deep]]"
locator: "Section 4.2.1"
review: draft
---

Training uses no dropout: no unit is omitted during a training pass.

```quote
We use a stochastic gradient descent optimizer (SGD) with per-sequence cross-entropy loss, and we report per-predicted-word average cross-entropy loss. We do not use dropout.
```

## Remarks

- The source states this for its word language models (Section 4.2.1).
