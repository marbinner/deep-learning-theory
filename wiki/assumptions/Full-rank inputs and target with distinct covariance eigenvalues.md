---
type: assumption
summary: The input Gram matrix and the input-output cross-covariance have full rank, the output dimension does not exceed the input dimension, and the target covariance has distinct eigenvalues.
axis: [data, target]
source: "[[kawaguchi2016deep]]"
locator: "Theorem 2.3"
review: draft
---

For a [[Deep linear network (definition)|deep linear network]] with training inputs $X \in \mathbb{R}^{n \times d}$ and labels $Y \in \mathbb{R}^{n \times c}$, the condition is that $X^\top X$ and $X^\top Y$ have full rank, that $c \le d$, and that the **target covariance matrix**

$$T = Y^\top X (X^\top X)^{-1} X^\top Y$$

has $c$ distinct eigenvalues.

```quote
Assume that $XX^{T}$ and $XY^{T}$ are of full rank with $d_{y}\leq d_{x}$ and $\Sigma$ has $d_{y}$ distinct eigenvalues.
```

> [!notation]
> - $Y$ — the matrix of the training labels, with row $i$ the label of $x_i$.
> - $T$ — the target covariance matrix $Y^\top X (X^\top X)^{-1} X^\top Y$.

## Remarks

- The source writes an input matrix with one column per example, so its `XX^T` and `XY^T` are $X^\top X$ and $X^\top Y$ here, and its `\Sigma` is $T$. The source writes the input and output dimensions as `d_x` and `d_y`; this note writes $d$ and $c$, and $c$ is the output dimension that [[Deep linear network (definition)]] declares.
- The condition is joint on the data and the target: $X^\top X$ is a property of the inputs alone, while $X^\top Y$ and $T$ involve the labels as well. Both parts name it, as the source states them together for the training set.
- Full rank of $X^\top X$ requires $n \ge d$; with $c \le d$, full rank of $X^\top Y$ requires only $n \ge c$, so the first is the binding condition. The distinct eigenvalues of $T$ are the analogue of the distinct eigenvalues assumed for the shallow case, and the source says the condition is easy to satisfy in practice ([[kawaguchi2016deep]], Section 2.3).
