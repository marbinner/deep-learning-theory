---
type: result
summary: For a feature supported on a sphere in a subspace of dimension at least two, adding any non-basis unit decoder direction strictly lowers the L1-regularized population risk of a basis dictionary.
rigor: proved
kind: proposition
provenance: published
source: "[[dalili2026subspace]]"
locator: "Section 3.2, Theorem 2, Proposition 2 and Remark 1"
assumes: ["[[Multi-dimensional feature supported on a spherical slice]]", "[[Sparse autoencoder (definition)]]", "[[Sparse autoencoders are trained with a sparsity penalty]]"]
independent-of: [target, initialization, algorithm, regime]
review: draft
---

Let feature $i$ lie on a sphere of radius $t$ in a subspace of dimension $D_i \ge 2$, and let $0 < \lambda < t/\sqrt{D_i}$ be the $\ell_1$ penalty strength. For an orthonormal basis of the feature subspace used as a unit-norm decoder, adding any unit direction in the subspace that is not equal to either sign of any basis vector strictly lowers the $\ell_1$-regularized population risk over inputs drawn uniformly from the sphere, even though the basis already spans the subspace. The source bounds the risk decrease from below by a positive term proportional to $(\lVert c \rVert_1 - 1)^2$ times the probability of the region of unit directions whose coordinate signs match the added direction, where $c$ are the coordinates of the added direction in the basis.

```quote
The risk decrease in Proposition 2 occurs without enlarging the decoder span, showing that the $\ell_{1}$-regularized risk favors additional non-basis directions over the basis alone. At fixed dictionary width, Theorem 5 in Appendix E.1.4 shows that a basis padded with duplicate columns is not a local minimizer. An arbitrarily small rotation of a duplicate lowers the risk while preserving the original basis. This separates representational capacity from objective preference and complements Bhalla et al. Bhalla et al. (2026), who give conditions for compact manifold capture by an idealized sparse decoder with a suitable fixed dictionary.
```

> [!notation]
> - $c$ — the coordinates of the added unit decoder direction in the orthonormal basis, a vector in $\mathbb{R}^{D_i}$.

## Proof

The source proves Theorem 2 by computing the residual of the optimal soft-thresholded basis code on a positive-measure set of unit directions, showing that the inactivity certificate for any non-basis direction is violated; Proposition 2 turns this violation into a strict decrease of the population risk by choosing a small coefficient for the added direction, and Remark 1 notes that this happens without enlarging the decoder span. The proof is in Appendix E.1.4.

## Remarks

The result is about the $\ell_1$-regularized population risk of a fixed decoder with optimized codes, not about amortized encoding or training dynamics, and the source says it does not establish preferences under other sparsity objectives such as TopK. It shows that splitting can be favored by the objective itself when a feature is multi-dimensional, even when a basis already reconstructs it exactly, without any hierarchy or feature co-occurrence.
