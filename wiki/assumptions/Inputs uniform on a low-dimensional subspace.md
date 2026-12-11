---
type: assumption
summary: The inputs are drawn uniformly from a k-dimensional subspace of the ambient cube, so the task has low-dimensional support while the ambient dimension stays large.
axis: data
source: "[[baykal2022theoretical]]"
locator: "Theorem 4.1"
review: draft
---

The inputs are drawn from a distribution that is uniform on a $k$-dimensional subspace of the cube $[-1,1]^d$, with $k \ll d$: the task lives on a low-dimensional linear manifold of the ambient space, and the ambient dimension $d$ may be large.

```quote
For any $f:[-1,1]^{d}\to\mathbb{R}$ that is $L$-Lipschitz, and for an input distribution $\mathcal{D}$ that is uniform on a $k$-dimensional subspace in $[-1,1]^{d}$, an LSH-based learner can learn $f$ to $\epsilon$-uniform error with $O(kL\sqrt{d}^{k}\log(L\sqrt{d}/\epsilon)/\epsilon^{k})$ samples using a hash table of size $O(L\sqrt{d}^{k}/\epsilon^{k})$ with probability $\geq 0.8$.
```

## Remarks

- The source states the condition inside Theorem 4.1 of [[baykal2022theoretical]]; its Theorem B.1 extends the same results to an unknown manifold with bounded curvature, and Theorem 4.3 states the same condition for its lower bound.
- The subspace is unknown to the learner: the source's routing function hashes the input without knowing which subspace it lies in (Section 4).
- The distribution is uniform on the subspace, with no density assumption inside it; [[In-distribution data on a low-dimensional subspace]] is a different condition, with a density and a dimension between the number of pretrained features and the ambient dimension.
- The condition bounds where the inputs live, not what the target is: the target of [[baykal2022theoretical]] is any $L$-Lipschitz function on the cube.