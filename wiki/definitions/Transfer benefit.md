---
type: definition
kind: quantity
summary: The fall in the best test risk on one task when a second task is learned jointly with it rather than alone.
source: "[[lampinen2019analytic]]"
locator: "Section 4"
review: draft
---

The **transfer benefit** that task $j'$ confers on task $j$ is

$$\mathcal{T}^{j \leftarrow j'} = R_j - R_{j \leftarrow j'},$$

where $R_j$ is the test risk on task $j$ of a student trained on task $j$ alone, at its optimal stopping time, and $R_{j \leftarrow j'}$ is the test risk on task $j$ of a student trained on tasks $j$ and $j'$ jointly, at its optimal stopping time. A positive value means that learning the two tasks together gives a lower test risk on task $j$ than learning it alone.

```quote
We define the transfer benefit that task B confers on task A to be $\mathcal{T}^{A\leftarrow B}\equiv\varepsilon^{\text{opt}}_{A}-\varepsilon^{\text{opt}}_{A\leftarrow B}$. A postive (negative) transfer benefit implies learning tasks A and B simultaneously yields a lower (higher) optimal test error on task A compared to just learning task A alone.
```

> [!notation]
> - $\mathcal{T}^{j \leftarrow j'}$ — the transfer benefit that task $j'$ confers on task $j$.

## Remarks

- The source names the two tasks A and B and writes their test errors as `\varepsilon^{opt}_A` and `\varepsilon^{opt}_{A\leftarrow B}`; this note writes the tasks $j$ and $j'$ and the risks $R_j$ and $R_{j \leftarrow j'}$, which are the same quantities under the squared loss.
- The definition is about two tasks, not about a representation learned on many tasks and then frozen. It measures a change in the test risk at the best stopping time, so it is negative when the second task interferes.
