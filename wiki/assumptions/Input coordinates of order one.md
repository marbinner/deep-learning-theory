---
type: assumption
axis: data
summary: Every coordinate of the input stays of the same order as the width grows, so the input does not shrink or grow with the width.
source: "[[hayou2024lora]]"
locator: "Section 3.1"
review: draft
---

Each coordinate of the input $x$ is of order one as the width $m$ grows: the input does not shrink or grow with the width. The paper writes this as $x = \Theta_n(1)$.

```quote
We assume that $x=\Theta_{n}(1)$ which means that input coordinates remain of the same order as we increase width.
```

## Remarks

- The paper writes the width as `n` and uses its own order notation; this note writes the width as $m$ and states the condition in words.
- The condition is on the scale of the input, not on its distribution: the paper's analysis uses one sample and does not average over inputs.
