---
type: assumption
summary: "The target of the deep linear network is a symmetric positive semidefinite matrix with the dimensions of the network's input and output."
axis: target
source: "[[nar2018step]]"
locator: "Theorem 2"
models: ["[[Deep linear network]]"]
review: draft
---

The target of the [[Deep linear network (definition)|deep linear network]] of depth $L$ is a square symmetric positive semidefinite matrix, with as many rows and columns as the network has inputs.

```quote
Assume that $R\in\mathbb{R}^{n\times n}$ is a symmetric positive semidefinite matrix, and given a set of points $\{x_{i}\}_{i\in[N]}$ which satisfy ${1\over N}\sum_{i=1}^{N}x_{i}x_{i}^{\top}=I$, the matrix $R$ is estimated as a multiplication of the square matrices $\{W_{j}\}_{j\in[L]}$ by minimizing
```

## Remarks

- The source calls this matrix `R`; here the target condition says symmetric positive semidefinite at the dimensions of the network's input and output.
- Theorem 2 adds identity initialization and the step-size bound for convergence of each weight matrix to the symmetric positive semidefinite root of the target.
