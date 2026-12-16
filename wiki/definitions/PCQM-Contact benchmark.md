---
type: definition
kind: object
summary: A long-range link-prediction task on 529,434 graphs that predicts pairs of distant nodes that are close in 3D space.
axis: [data, target]
source: "[[barbero2024locality]]"
locator: "Section 6 and Appendix B.1"
review: draft
---

The **PCQM-Contact benchmark** is a link-prediction task on the $529{,}434$ graphs of the Long Range Graph Benchmark: the target is whether a pair of nodes that are distant in graph distance are close in three-dimensional space, and the performance measure is mean reciprocal rank.

```quote
We consider the Peptides ($15\,535$ graphs) and PCQM-Contact ($529\,434$ graphs) datatsets, from the Long Range Graph Benchmark (LRGB). [...] PCQM-Contact is a link-prediction task, in which the goal is to predict pairs of distant nodes that will be adjacent in 3D space.
```

## Remarks

The source uses a $90\%/5\%/5\%$ train/validation/test split and trains for $200$ epochs on this task (Appendix B.1).
