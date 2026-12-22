---
type: assumption
summary: Three limits are taken one after the other, first the width and the depth, then the number of training examples, and last the input dimension.
axis: regime
source: "[[narovlansky2026early]]"
locator: "Abstract; Section 6"
implies: ["[[Width and depth to infinity at a fixed training set]]"]
review: draft
---

The limits are taken in a fixed order. First [[Width and depth to infinity at a fixed training set|the width and the depth tend to infinity at a fixed training set]]. Then the number $n$ of training examples tends to infinity, so that every average over the sample becomes an average over the data distribution. Last the input dimension $d$ tends to infinity. The number of training steps stays fixed throughout.

```quote
We analyze networks in a sequential limit where first width and depth diverge, then the number of training data points diverges, and finally the input dimension diverges.
```

## Remarks

- The number of examples is larger than every power of the input dimension. What the network fails to learn in this limit is therefore not due to a lack of examples.
- The order matters: no statement is made for a width, a sample size and an input dimension that grow together.
