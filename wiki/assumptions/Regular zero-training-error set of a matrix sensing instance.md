---
type: assumption
summary: The target rank is at least the number of measurements divided by the matrix side length, and the linearization of the measurement map is full rank near the zero-training-error set.
axis: data
source: "[[eftekhari2020limitations]]"
locator: "Assumption 3.1(i)-(ii)"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

In [[Matrix factorization regression|matrix sensing]] with target $Z^\star$ of rank at most $r$ and $k$ measurements, the target rank satisfies

$$\frac{k}{D} \le \operatorname{rank}(Z^\star) \le r,$$

and the zero-training-error set

$$\mathcal{M} := \{ U \in \mathbb{R}^{D \times r} : \mathcal{A}(UU^\top) = v,\; \lVert U \rVert \le \xi \}$$

is regular: for every $U$ in an open neighborhood of $\mathcal{M}$,

$$\operatorname{rank}\bigl(\Delta \mapsto \mathcal{A}(\Delta U^\top)\bigr) = k,$$

equivalently, the matrices $A_1 U, \dots, A_k U$ span a $k$-dimensional subspace of $\mathbb{R}^{D \times r}$.

```quote
- (i)

(Recoverable). Assume that $m/d\leq\mathrm{rank}(X^{\natural})\leq p$.

- (ii)

(Manifold). Assume that $\mathrm{rank}(\Delta\rightarrow\mathcal{A}(\Delta U^{\top}))=m$,
for every $U$ that belongs to an open neighborhood of the set $\mathcal{M}_{b}$ in (manifold).
Equivalently, assume that the matrices $\{A_{i}U\}_{i=1}^{m}$ span an $m$-dimensional subspace of $\mathbb{R}^{d\times p}$, for every $U$ in an open neighborhood of $\mathcal{M}_{b}$.
```

> [!notation]
> - $\xi$ — the bound on the spectral norm of the target and of the factors in the zero-training-error set.
> - $\mathcal{M}$ — the zero-training-error set: the factors of norm at most $\xi$ whose product fits all measurements.
> - $\Delta$ — a perturbation matrix of the factor.
> - $v$ — the vector of measurements $\mathcal{A}(Z^\star)$.

## Remarks

- The source writes the side length as `d`, the number of measurements as `m`, the factorization dimension as `p`, the measurement vector as `b` and the zero-training-error set as `\mathcal{M}_b`; this note uses $D$, $k$, $r$, $v$ and $\mathcal{M}$.
- The source calls the rank condition Assumption 3.1(ii) a linear independence constraint qualification for the feasibility problem $\mathcal{A}(UU^\top) = v$; it says the condition is often difficult to verify in practice beyond the generic Gaussian operator of its Theorem 1.2 ([[eftekhari2020limitations]], Remark 3.5).
- The source notes that $\mathcal{M}$ may contain infinitely many matrices of nonzero test error, so the zero-training-error set is not the set of planted matrices.
