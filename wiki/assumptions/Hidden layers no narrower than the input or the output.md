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

```quote
An additional point to make is that Theorem 1 poses a structural limitation on the linear neural network.
Namely, it requires the dimension of each hidden layer ($d_{i},~i=1,\ldots,N-1$) to be greater than or equal to the minimum between those of the input ($d_{0}$) and output ($d_{N}$).
Indeed, in order for the initial end-to-end matrix $W_{1:N}(0)$ to have deficiency margin $c>0$, it must (by Claim 1) have full rank, and this is only possible if there is no intermediate dimension $d_{i}$ smaller than $\min\{d_{0},d_{N}\}$.
```

## Remarks

- The condition is what the source gives for the initial end-to-end matrix to be able to have a positive [[deficiency margin at initialization]]: a positive margin forces it to have full rank (Claim 1 of the source), and that is only possible if no hidden width is smaller than the smaller of the input and the output.
- It rules out bottlenecks that force the network's map to have rank below $\min(c,d)$. It places no other restriction on the widths or on the depth.
