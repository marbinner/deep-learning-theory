---
type: assumption
summary: The width and the depth of the network tend to infinity while the training set, the input dimension and the number of training steps stay fixed.
axis: regime
source: "[[narovlansky2026early]]"
locator: "Abstract; Section 1, Eq. (1.6)"
implies: ["[[Depth of the architecture tends to infinity]]"]
review: draft
---

The width $m$ and the depth $L$ of the network both tend to infinity. The training sample, its size $n$, the input dimension $d$ and the number of training steps stay fixed.

```quote
This is a more refined setup compared to the typical mean-field theory analysis in which depth and width diverge but the number of training datapoints and input dimension are fixed.
```

## Remarks

- The source takes the two limits together and does not study how the result depends on their order or on the ratio of the depth to the width.
- [[Width tending to infinity at a fixed depth]] and [[Depth tending to infinity at a fixed width]] each hold one of the two sizes fixed. Here both grow.
- [[Depth times block width large against the hidden dimension]] is a condition on finite sizes, under which an error bound is proved.
