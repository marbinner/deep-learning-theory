---
type: result
summary: For a positive semidefinite target of rank at most r and a measurement operator with the restricted isometry property, every local minimum of the factorized squared-error objective recovers the target exactly.
rigor: proved
kind: theorem
provenance: published
source: "[[bhojanapalli2016global]]"
locator: "Theorem 4.1"
assumes: ["[[Matrix factorization regression]]", "[[Restricted isometry property of the measurement operator]]", "[[Low-rank positive semidefinite target matrix]]"]
independent-of: [initialization, algorithm, regime]
excludes: ["[[Spurious local minimum]]"]
models: ["[[Matrix factorization]]"]
review: draft
---

Let the target $Z^\star \in \mathbb{R}^{D \times D}$ be a [[Low-rank positive semidefinite target matrix|positive semidefinite matrix of rank at most $r$]], let the measurement operator $\mathcal{A}$ satisfy the [[Restricted isometry property of the measurement operator|restricted isometry property of order $2r$]], and let $v = \mathcal{A}(Z^\star)$ be the noiseless measurements. Consider the objective of [[Matrix factorization regression]],

$$f(U) = \lVert \mathcal{A}(U U^\top) - v \rVert^2 , \qquad U \in \mathbb{R}^{D \times r} .$$

Then every local minimum $U$ of $f$ satisfies

$$U U^\top = Z^\star .$$

```quote
Consider the optimization problem (2) where $\bm{y}=\mathcal{A}(\bm{X^{*}})$, $\mathcal{A}$ satisfies $(2r,\delta_{2r})$-RIP with $\delta_{2r}<\frac{1}{5}$, and $\operatorname{rank}(\bm{X^{*}})\leq r$. Then, for any local minimum $\bm{U}$ of $f(\bm{U})$: $$\bm{U}\bm{U}^{\top}=\bm{X^{*}}.$$
```

## Proof

In the source, Section 4. The first-order optimality condition bounds the component of the error $U U^\top - Z^\star$ in the directions spanned by the factor, and the second-order necessary condition, through the restricted isometry property, bounds it in the orthogonal directions; the two bounds are incompatible unless the error vanishes when $\delta_{2r} < 1/5$.

## Remarks

- The theorem is about the loss surface and not about an algorithm: it does not say that gradient descent reaches a global minimum, only that if it reaches a local minimum then that minimum is global.
- The source's noisy version (Theorem 3.1) replaces the equality by a bound on the Frobenius distance from the target that decreases as the number of measurements grows, with probability at least $1 - 10/D^2$, under the stricter constant $\delta_{2r} < 1/10$.
- The source proves the same conclusion for targets that are only approximately low rank (Theorem 3.4), with an error that grows with the distance of the target from its best rank-$r$ approximation.
- The source writes the side of the matrix as `n` and the number of measurements as `m`; this note writes $D$ and $k$, as [[Matrix factorization (definition)]] does.
