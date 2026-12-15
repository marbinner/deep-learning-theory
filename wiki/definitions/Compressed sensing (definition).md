---
type: definition
kind: object
summary: Recovering a sparse signal from fewer linear measurements than its dimension, with an unknown support and a known measurement matrix.
axis: [data, target]
source: "[[kutyniok2013theory]]"
locator: "Section 1.1"
review: draft
---

**Compressed sensing** is the problem of recovering a signal $\theta^\star \in \mathbb{R}^d$ that is $r$-sparse, meaning that it has at most $r$ nonzero coordinates, from $n < d$ linear measurements $y = X \theta^\star$ with a design matrix $X \in \mathbb{R}^{n \times d}$ whose columns are all nonzero. The rows of $X$ are the measurement vectors and $y$ is the vector of measurements. The support of $\theta^\star$ is unknown, and a recovery method returns an estimate $\hat\theta$ from $X$ and $y$. The theory asks when a recovery method, in particular $\ell_1$ minimization, finds $\theta^\star$, and how many measurements suffice.

```quote
Then the Compressed Sensing Problem can be formulated as
follows: Recover $x$ from knowledge of

$$y=Ax,$$

or recover $c$ from knowledge of

$$y=A\Phi c.$$

In both cases, we face an underdetermined linear system of equations
with sparsity as prior information about the vector to be recovered
– we do not however know the support, since then the solution could be
trivially obtained.
```

> [!notation]
> - $r$ — the number of nonzero coordinates of the target.

## Remarks

- The source writes `A` for the measurement matrix, with `m` rows and `n` columns and no zero columns; this note writes $X \in \mathbb{R}^{n \times d}$ for the design matrix, with $n$ rows that are the measurements and $d$ columns. The normalization used by the wiki scales the source's matrix by $\sqrt{n}$, so that $X^\top X/n$ equals the source's Gram matrix on any set of columns and the restricted isometry constants are those of the source. The measurements of this note are $y = X \theta^\star$, equal to the source's measurements scaled by $\sqrt{n}$; scaling the matrix and the measurements by the same factor leaves the recovery problem unchanged.
- The source also allows a signal sparse in a frame, writing `x = \Phi c` and `y = A\Phi c`; this page treats the case in which the signal itself is sparse, which the survey says is the case most results assume.
- The procedure that minimizes the $\ell_1$ norm subject to the exact measurements is the [[Minimum l1-norm interpolator]], called basis pursuit in the survey; with noisy measurements the constraint is relaxed in [[Basis pursuit with a noise bound]].
