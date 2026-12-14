---
type: definition
kind: procedure
aliases: [Ridgeless least squares estimator, Min-norm least squares estimator]
summary: The least squares solution of smallest Euclidean norm, which fits the training data exactly whenever an exact fit exists.
axis: algorithm
source: "[[hastie2022surprises]]"
locator: "Section 2.2, Eq. (4)"
implies: ["[[Exact minimizer of the training objective]]"]
review: draft
---

Given training inputs $X \in \mathbb{R}^{n \times p}$ and labels $y \in \mathbb{R}^n$, the **minimum-norm least squares estimator** is

$$\hat\beta = \arg\min \left\{ \lVert \theta \rVert : \theta \text{ minimizes } \lVert y - X \theta \rVert^2 \right\} = (X^\top X)^{+} X^\top y ,$$

where $(X^\top X)^{+}$ is the pseudoinverse of $X^\top X$.

```quote
We consider the minimum $\ell_{2}$ norm (min-norm) least squares regression estimator, of $y$ on $X$, defined by [...] This can be equivalently written as $\hat{\beta}=(X^{T}X)^{+}X^{T}y$, where $(X^{T}X)^{+}$ is the pseudoinverse of $X^{T}X$. [...] When $X$ has full column rank the min-norm least squares estimator reduces to $\hat{\beta}=(X^{T}X)^{-1}X^{T}y$, the usual least squares estimator. When $X$ has rank $n$, importantly, this estimator interpolates the training data: $y_{i}=x_{i}^{T}\hat{\beta}$, for $i=1,\ldots,n$.
```

> [!notation]
> - $\hat\beta$ — the minimum-norm least squares estimator.

## Remarks

- When $X$ has full column rank, which requires $p \le n$, it is the ordinary least squares estimator $(X^\top X)^{-1} X^\top y$.
- When $X$ has rank $n$, which requires $p \ge n$, it interpolates: $x_i^\top \hat\beta = y_i$ for every training point.
- It is the limit of the ridge estimator as the penalty goes to zero, which is why it is also called *ridgeless*.
