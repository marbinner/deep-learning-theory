---
type: assumption
axis: regime
summary: The width of the network tends to infinity while the rank of the low-rank adapters stays fixed.
source: "[[hayou2024lora]]"
locator: "Section 4"
review: draft
---

The width $m$ of the network tends to infinity, while the rank of the low-rank adapters is held fixed. The paper analyses the finetuning dynamics in this limit and states that it represents the practical case in which the rank is much smaller than the width.

```quote
In all the results, LoRA rank $r$ is considered fixed and finetuning dynamics are analyzed in the limit of infinite-width. This setup fairly represents practical scenarios where $r\ll n$ and $r$ is generally small.
```


## Remarks

- The paper writes the width as `n`; this note writes it as $m$, the wiki's symbol for the width.
- The limit is about the width of the trained network, not about the number of training examples; the paper's analysis uses a single sample.
