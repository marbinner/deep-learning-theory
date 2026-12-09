---
type: assumption
summary: Every component of the targets along an eigenvector of the data Gram matrix is at least a constant over the square root of the number of samples.
axis: target
source: "[[li2022analyzing]]"
locator: "Assumption C.2"
review: draft
---

Let $X \in \mathbb{R}^{n \times d}$ be the matrix whose rows are the training inputs, $Y \in \mathbb{R}^{n}$ the vector of training labels, and $v_1, \dots, v_r$ the eigenvectors of $X^\top X$ belonging to its nonzero eigenvalues, where $r = \operatorname{rank}(X)$. There is a constant $\kappa = \Omega(r^{-1})$ such that for every $i \in \{1, \dots, r\}$

$$\frac{z_i}{\sqrt{n}} \ge \kappa, \qquad z_i = Y^\top v_i.$$

> [!notation]
> - $Y$ — the vector of the training labels, in $\mathbb{R}^{n}$.
> - $r$ — the rank of the data Gram matrix $X^\top X$: the number of its nonzero eigenvalues.
> - $v_i$ — the eigenvector of the data Gram matrix belonging to its $i$-th largest eigenvalue.
> - $\kappa$ — the lower bound on the components of the targets along the eigenvectors of the data Gram matrix.
> - $z_i$ — the projection of the targets onto the eigenvector $v_i$.

```quote
There exists $\kappa=\Omega(r^{-1})$ such that $\min_{i\in[r]}\{z_{i}/\sqrt{n}\}\geq\kappa$. [...] The second assumes that all components $z_{i}={\bm{Y}}^{\top}{\bm{v}}_{i}$ are not too small. [...] Note the second part of the assumption is a relaxed version of Assumption 3.7.
```

## Remarks

- The condition says that the targets are not too small along any eigenvector of the data Gram matrix: their projections onto all of the top-$r$ directions are bounded below, up to the factor $\sqrt{n}$.
- The source states the constant as $\kappa = \Omega(r^{-1})$ and uses it in the lower bounds on the number of samples in its Theorem 3.
