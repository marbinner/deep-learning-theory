---
type: assumption
summary: The training inputs span a subspace whose dimension is smaller than the input dimension minus the number of pretrained features.
axis: regime
source: "[[kumar2022fine]]"
locator: "Section 3.1"
review: draft
---

Let $X \in \mathbb{R}^{n \times d}$ be the matrix of training inputs, with row space $\mathcal{S}$ of dimension $\rho$. The input dimension is larger than the training span plus the number of features: $1 \le \rho < d - \kappa$.

```quote
Let $X\in\mathbb{R}^{n\times d},X\neq 0$ be a matrix encoding $n$ training examples from $P_{\mathsf{id}}$ where each of the $n$ rows is a training input. [...] Let $S=\mbox{rowspace}(X)$ be the $m$-dimensional subspace spanning the training examples. We consider an overparameterized setting where $1\leq m<d-k$.
```

> [!notation]
> - $\rho$ — the dimension of the row space of the training inputs.
> - $\mathcal{S}$ — the row space of the training inputs.
> - $\kappa$ — the number of pretrained features.

## Remarks

- The source writes the dimension of the training span as `m`, and the number of features as `k`. This note writes $\rho$, because the wiki uses $m$ for a width.
- The condition says that the span of the training data is narrower than the input space by more than the number of features, which is the overparameterized regime of the source.