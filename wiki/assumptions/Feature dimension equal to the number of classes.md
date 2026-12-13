---
type: assumption
summary: The dimension of the last-layer feature space equals the number of classes, the case that the first landscape result for the unconstrained features model left out.
axis: architecture
source: "[[shen2024geometric]]"
locator: "Theorem 1.1 and Theorem 1.2"
assumes: ["[[Unconstrained last-layer features]]"]
implies: ["[[Feature dimension at least the number of classes]]"]
review: draft
---

The dimension $m$ of the last-layer feature space of the [[Unconstrained last-layer features|unconstrained last-layer features]] equals the number of classes $C$. The classifier is then a square matrix of size $C$.

```quote
Assume that the feature dimension $d$ is equal to the number of classes $K$.
```

## Remarks

- The source writes the feature dimension as `d` and the number of classes as `K`; this wiki writes $m$ and $C$, as [[Feature dimension at least the number of classes]] does.
- It is the boundary case of the condition $m \ge C$, under which the global minimizers are known, and the case that the strict-saddle result of [[zhu2021geometric]] excludes by requiring $m > C$.
