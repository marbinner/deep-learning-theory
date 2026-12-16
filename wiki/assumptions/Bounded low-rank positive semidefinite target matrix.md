---
type: assumption
summary: The matrix to be recovered is positive semidefinite, has rank at most the factorization dimension, and has spectral norm strictly below a known bound.
axis: target
source: "[[eftekhari2020limitations]]"
locator: "Section 2, (model), and Assumption 3.1(i)"
uses: ["[[Matrix factorization regression]]"]
implies: ["[[Low-rank positive semidefinite target matrix]]"]
review: draft
---

The target of [[Matrix factorization regression|matrix sensing]] is a symmetric positive semidefinite matrix $Z^\star \in \mathbb{R}^{D \times D}$ with

$$0 \preceq Z^\star \prec \xi^2 I_D$$

for some known bound $\xi > 0$, and its rank is at most $r$, the number of columns of the factor $U$. Thus $Z^\star$ is a positive semidefinite matrix of rank at most the factorization dimension, with spectral norm strictly below $\xi^2$.

```quote
For $\xi>0$, consider a model $X^{\natural}\in\mathbb{R}^{d\times d}$ such that

$\displaystyle 0\preceq X^{\natural}\prec\xi^{2}I_{d},$

(model)

where
$I_{d}\in\mathbb{R}^{d\times d}$ is the identity matrix, and $A\preceq B$ means that $B-A$ is a positive semi-definite (PSD) matrix. Likewise, $A\prec B$ means that $B-A$ is a positive definite matrix. As suggested by (model), we limit ourselves to PSD matrices throughout, similar to [2, 11].
Note also that (model) conveniently assumes a priori knowledge of (an estimate of) $\|X^{\natural}\|$, where $\|\cdot\|$ stands for the spectral norm. To gauge the complexity of a model, we will rely on rank and effective rank, defined below.
[...]
#### Assumption 3.1 .

Consider the framework specified by (model) and (sense).
For an integer $p$, consider also the (flow), initialized at $U_{0}\in\mathbb{R}^{d\times p}$.

- (i)

(Recoverable). Assume that $m/d\leq\mathrm{rank}(X^{\natural})\leq p$.
```

> [!notation]
> - $\xi$ — the bound on the spectral norm of the target: $\lVert Z^\star \rVert < \xi^2$.

## Remarks

- The source writes the target as `X^{\natural}`, the side length as `d`, the factorization dimension as `p` and the number of measurements as `m`; this note writes $Z^\star$, $D$, $r$ and $k$, as [[Matrix factorization regression]] does.
- The source also states in Assumption 3.1(i) that $m/d \le \operatorname{rank}(X^{\natural})$; that lower bound on the target rank is recorded in [[Regular zero-training-error set of a matrix sensing instance]].
- This assumption is stronger than [[Low-rank positive semidefinite target matrix]] only in adding the spectral-norm bound and the rank comparison with the factorization dimension; it implies that condition.
