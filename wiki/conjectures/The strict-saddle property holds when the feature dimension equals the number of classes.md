---
type: conjecture
summary: The landscape result for the unconstrained features model with cross-entropy extends from a feature dimension strictly larger than the number of classes to equality.
status: proved
provenance: published
source: "[[zhu2021geometric]]"
locator: "Section 3.2, remark after Theorem 3.2"
assumes: ["[[Unconstrained last-layer features]]", "[[Balanced class sizes]]"]
uses: ["[[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima]]"]
review: draft
---

The conclusion of [[The regularized cross-entropy loss in the unconstrained features model has no spurious local minima|the strict-saddle result]] holds also when the feature dimension equals the number of classes, $m = C$, and not only when $m > C$.

## Remarks

[[zhu2021geometric]] state this as a conjecture in the remark after their Theorem 3.2. Their proof constructs the negative-curvature direction inside the null space of the classifier matrix, which is guaranteed to be nontrivial when $m > C$; when $m = C$ the matrix is square and its null space may be trivial. They write that a more sophisticated analysis could establish the result. They report experiments with $m = C$ in which neural collapse persists and accuracy is not lower than with a larger feature dimension (their Section 4.3), but those experiments test the end state, not the strict-saddle property.

[[shen2024geometric]] prove it ([[When the feature dimension equals the number of classes the regularized cross-entropy loss in the unconstrained features model has no spurious local minima]]). At a critical point, each column of the gradient of the cross-entropy term in the logits sums to zero. So the classifier has rank at most $C - 1$, even when it is square, and its null space is not trivial. The negative-curvature direction of [[zhu2021geometric]] is then available. The proof is in a preprint on arXiv that names no journal or conference.
