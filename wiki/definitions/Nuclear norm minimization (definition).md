---
type: definition
kind: procedure
summary: The estimator that returns the matrix of smallest nuclear norm among those that reproduce the measurements, a convex surrogate for the rank.
axis: [algorithm, objective]
source: "[[recht2010guaranteed]]"
locator: "Section 2, problem (2.7), and Section 3, problem (3.1)"
models: ["[[Matrix sensing]]"]
review: draft
---

**Nuclear norm minimization** is the estimator that returns the matrix of smallest nuclear norm among those that reproduce the measurements of [[Matrix sensing (definition)|matrix sensing]]:

$$\hat Z = \arg\min_{Z} \left\{ \lVert Z \rVert_\star : \mathcal{A}(Z) = v \right\} ,$$

where the **nuclear norm** $\lVert Z \rVert_\star$ is the sum of the singular values of $Z$. It is a convex problem, a semidefinite program, and it is the convex surrogate for the rank: on the set of matrices of operator norm at most one, the nuclear norm is the convex envelope of the rank.

```quote
Let us turn now to the study of equality-constrained norm minimization problems where we are searching for a matrix $X\in\mathbb{R}^{m\times n}$ of minimum nuclear norm belonging to a given affine subspace. In our applications, the subspace is usually described by linear equations of the form $\mathcal{A}(X)=b$, where $\mathcal{A}:\mathbb{R}^{m\times n}\rightarrow\mathbb{R}^{p}$ is a linear mapping.
```

> [!notation]
> - $\hat Z$ — the matrix returned by the estimator.

## Remarks

- The source writes the estimator's output as `X^*` and the constraint as $\mathcal{A}(X)=b$; this note writes $\hat Z$ and $\mathcal{A}(Z)=v$, as [[Matrix sensing (definition)]] does.
- The estimator is stated for exact measurements. The source says that its results address only the noiseless case, and that the behaviour under noise is left open ([[recht2010guaranteed]], Section 7).
- The problem is convex and can be written as a semidefinite program, which the source gives as problem (2.8), using the SDP characterizations (2.5)-(2.6) of the nuclear and operator norms; it is the matrix analogue of $\ell_1$ minimization for sparse vectors ([[recht2010guaranteed]], Section 2).
