---
type: assumption
summary: "The target of the deep linear network is a nonzero matrix with the dimensions of the network's input and output."
axis: target
source: "[[nar2018step]]"
locator: "Theorem 1"
models: ["[[Deep linear network]]"]
review: draft
---

The linear map to be learned by the [[Deep linear network (definition)|deep linear network]] of depth $L$ is a nonzero target matrix with the output dimension of the network as rows and the input dimension as columns.

```quote
Given a nonzero matrix $R\in\mathbb{R}^{n_{L}\times n_{0}}$ and a set of points $\{x_{i}\}_{i\in[N]}$ in $\mathbb{R}^{n_{0}}$ that satisfy ${1\over N}\sum_{i=1}^{N}x_{i}x_{i}^{\top}=I$, assume that $R$ is estimated as a multiplication of the matrices $\{W_{j}\}_{j\in[L]}$ by minimizing the squared error loss
```

## Remarks

- The source calls this matrix `R`; the note states the condition without renaming the matrix.
- The assumption only fixes that the target is nonzero; the remaining conditions of Theorem 1 are the whitened inputs and the squared error loss.
