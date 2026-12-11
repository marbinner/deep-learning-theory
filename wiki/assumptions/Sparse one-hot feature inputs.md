---
type: assumption
aliases: [Sparse one-hot inputs, One-hot feature inputs]
summary: The input is a sparse sum of one-hot feature indicators, each scaled to a value drawn uniformly from a fixed interval.
axis: data
source: "[[braun2025apd]]"
locator: "Section 3.1"
review: draft
---

The input $x$ is a sparse sum of one-hot $m$-dimensional feature indicators: each of the $m$ features is either absent, contributing the zero vector, or present, contributing a one-hot vector scaled to a value drawn uniformly from a fixed interval. A datapoint activates only some of the features, and the rest of the coordinates of $x$ are zero. The toy model of superposition draws these values from $[0,1]$; [[Sparse uniform feature inputs]] records the wider condition under which the compressed-computation and cross-layer models train.

```quote
The model is trained to reconstruct its inputs, which are sparse sums of one-hot $m_{2}$-dimensional input features, scaled to a random uniform distribution $[0,1]$.
```

## Remarks

- The source writes the number of features `m_{2}` and takes the interval to be $[0,1]$ in the toy model of superposition; the compressed-computation experiments of the same paper take the active features to be uniform on $[-1,1]$ instead, which [[Sparse uniform feature inputs]] records.
- The condition fixes the distribution of the inputs only. It says nothing about which features are active on a given datapoint beyond sparsity, and the sources train on the same distribution they evaluate on.
- This is a narrower condition than [[Sparse independent features]]: the features are not merely sparse and independent here but one-hot, and the interval of the active values is fixed by the source rather than by an importance weight.