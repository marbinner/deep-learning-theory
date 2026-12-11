---
type: result
summary: Under a restricted isometry property of order six times the rank with a constant below one tenth, the matrix of smallest nuclear norm that reproduces the measurements is the planted low-rank matrix itself.
rigor: proved
kind: theorem
provenance: published
source: "[[recht2010guaranteed]]"
locator: "Theorem 3.3, restated under the squared form"
assumes: ["[[Matrix sensing (definition)]]", "[[Nuclear norm minimization (definition)]]", "[[Restricted isometry property of order six times the rank]]"]
independent-of: [architecture, initialization, regime]
about: ["[[Matrix sensing]]"]
models: ["[[Matrix sensing]]"]
review: draft
---

Let the target $Z^\star \in \mathbb{R}^{D_1 \times D_2}$ of [[Matrix sensing (definition)|matrix sensing]] have rank at most $r$, let the measurement operator satisfy the [[Restricted isometry property of order six times the rank|restricted isometry property of order $6r$ with constant below one tenth]] in the squared form of the assumption note, and let the measurements be exact, $v = \mathcal{A}(Z^\star)$. Then the solution of [[Nuclear norm minimization (definition)|nuclear norm minimization]] is the target:

$$\hat Z = \arg\min_{Z} \left\{ \lVert Z \rVert_\star : \mathcal{A}(Z) = v \right\} = Z^\star .$$

```quote
Next, we state a weak $\ell_{1}$-type recovery theorem whose proof mimics the approach in [12], but for which a few details need to be adjusted when switching from vectors to matrices. [...] Suppose that $r\geq 1$ is such that $\delta_{5r}<1/10$. Then $X^{*}=X_{0}$.
```

> [!notation]
> - $E$ — the error between the estimate and the target, $E = \hat Z - Z^\star$.

## Proof

In the source, Section 3, after Lemma 3.4. Write $E = \hat Z - Z^\star$ for the error and split it as $E = E_0 + E_1$, where $E_0$ has rank at most $2r$ and $E_1$ is orthogonal to the row and column spaces of $Z^\star$ (Lemma 3.4). Optimality of $\hat Z$ and the additivity of the nuclear norm on matrices with orthogonal row and column spaces give $\lVert E_0 \rVert_\star \ge \lVert E_1 \rVert_\star$ (Lemma 2.3). Splitting $E_1$ into blocks of rank at most $3r$ and applying the restricted isometry property of order $5r$ bounds $\lVert \mathcal{A}(E) \rVert$ from below by a positive multiple of $\lVert E_0 \rVert_{\mathrm{F}}$ unless $E_0 = 0$, and the factor is positive under the condition of this note: in the source's linear form the constants are below one tenth, so nine times the constant of order $3r$ plus eleven times that of order $5r$ is below two. Since $\mathcal{A}(E) = 0$, the error vanishes.

## Remarks

- This note restates the source's Theorem 3.3 in the squared form of [[Restricted isometry property of order six times the rank]]. The source states the theorem for its constant of order $5r$ below one tenth, in the form in which the measurements distort the Frobenius norm itself rather than its square. The condition of this note, the squared form with the constant of order $6r$ below one tenth, implies the source's: a constant $\rho$ in the squared form gives the constant $1 - \sqrt{1-\rho}$ in the linear form, which is below one tenth when $\rho$ is, and the constant of order $5r$ is at most that of order $6r$.
- The theorem is for exact measurements. The source says that its results address only the noiseless case and leaves the behaviour under noise open ([[recht2010guaranteed]], Section 7).
- The target need not be positive semidefinite, and the matrix need not be square: the theorem is stated for a matrix of rank at most $r$ of any shape, and the positive semidefinite case of [[Matrix factorization regression]] is one instance.
- The conclusion is that the convex estimator returns the target, not that every method does: the theorem says nothing about gradient descent on a factorization of the matrix, which is the subject of [[Every local minimum of the factorized matrix sensing objective is global under the restricted isometry property]].
- The source writes the target as `X_0`, the estimator's output as `X^*`, the numbers of rows and columns as `m` and `n`, and the number of measurements as `p`; this note writes $Z^\star$, $\hat Z$, $D_1$, $D_2$ and $k$.
