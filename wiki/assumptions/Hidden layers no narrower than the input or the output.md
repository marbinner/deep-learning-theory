---
type: assumption
summary: Every hidden layer is at least as wide as the smaller of the input and the output dimension, so no layer forces the network's map to be rank deficient.
axis: architecture
source: "[[arora2019convergence]]"
locator: "Section 3.2.1"
models: ["[[Deep linear network]]"]
review: draft
---

In a [[deep linear network (definition)|deep linear network]] of depth $L$, every hidden width satisfies

$$m_l \ge \min(c, d) \qquad \text{for } l = 1, \dots, L-1 ,$$

where $c$ is the output dimension and $d$ the input dimension.

## Remarks

- The condition is necessary for the existence of an initialization with a positive [[deficiency margin at initialization]]: a matrix of rank at most $m_l$ cannot be close to a full-rank target without being close to a rank-deficient one.
- It rules out bottlenecks that force the network's map to have rank below $\min(c,d)$. It places no other restriction on the widths or on the depth.
