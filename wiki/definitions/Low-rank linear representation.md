---
type: definition
kind: object
summary: A shared representation that maps an input to m features by a fixed linear map, with m much smaller than the input dimension.
axis: architecture
source: "[[du2021fewshot]]"
locator: "Section 4"
review: draft
---

A **low-rank linear representation** into $m$ features is a map

$$g(x) = A^\top x, \qquad A \in \mathbb{R}^{d \times m},$$

with $m \ll d$, and every task function is a linear map of the features, so that the composite of task $j$ is $x \mapsto w_j^\top g(x)$, a linear map of rank at most $m$. The class of representations is the set of all such matrices $A$.

```quote
In this section, we consider the case where the representation is a linear map from the original input space $\mathbb{R}^{d}$ to a low-dimensional space $\mathbb{R}^{k}$ ($k\ll d$). Namely, we let the representation function class be $\Phi=\{{\bm{x}}\mapsto B^{\top}{\bm{x}}\mid B\in\mathbb{R}^{d\times k}\}$.
```

> [!notation]
> - $g$ — the shared representation.
> - $A$ — the matrix of the low-rank linear representation: its columns span the feature space.

## Remarks

- The source writes the representation as `\phi`, its parameter matrix as `B`, the number of features as `k` and the task vectors as `w_t`. This note writes the representation $g$, as [[Transfer learning risk]] does, the matrix $A$ and the number of features $m$, because $B$ is the batch size in this wiki and $k$ is an index.
- Nothing forces $A$ to have orthonormal columns here, so the parameterization is redundant: $A$ and $A R$ for an invertible $m \times m$ matrix $R$ give the same composite functions after the task vectors are changed to $R^{-1} w_j$. [[tripuraneni2020theory]] restrict the same class to matrices with orthonormal columns (Section 4.1).
- The class is the representation class of [[du2021fewshot]] specialized to linear maps. The paper also treats a general representation class of dimension $m$, which is the same definition with $g$ ranging over a general class instead of over the linear maps.
