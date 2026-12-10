---
type: result
summary: On a set whose elements come from a countable universe, every permutation-invariant function is a sum of per-element features followed by an output map, and every such sum is permutation invariant.
rigor: proved
kind: theorem
provenance: published
source: "[[zaheer2017deep]]"
locator: "Theorem 2"
assumes: ["[[Permutation-invariant target]]", "[[Countable universe of set elements]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Universality of invariant and equivariant networks]]"]
review: draft
---

Let $\mathcal{U}$ be a finite set whose elements lie in a countable universe, and let $f$ be a [[Permutation-invariant target|permutation-invariant target]] on such sets. Then $f$ is a [[Sum-decomposition]]: there are maps $\psi$ and $\rho$ with

$$f(\mathcal{U}) = \rho\left(\sum_{s \in \mathcal{U}} \psi(s)\right)$$

for every such set, and conversely every map of that form is permutation invariant. The maps need not be continuous.

```quote
A function $f(X)$ operating on a set $X$ having elements from a countable universe, is a valid set function, i.e., invariant to the permutation of instances in $X$, iff it can be decomposed in the form $\rho\left(\sum_{x\in X}\phi(x)\right)$, for suitable transformations $\phi$ and $\rho$.
```

## Proof

Theorem 2 of [[zaheer2017deep]], proved in its Appendix A.1. Sufficiency is immediate: a sum over the elements does not see their order. For necessity the countable universe is enumerated, the element with index $j$ is sent to $4^{-j}$, and the sum over a set is the base-four expansion of a number that names the set; the output map is then defined on those sums. No continuity is required, and the construction is not continuous in general.

## Remarks

- The theorem is an exact characterization, not an approximation: it says which functions on sets are sum-decompositions, and the maps it produces may be discontinuous. [[wagstaff2019limitations]] shows that for some invariant functions on the rationals every sum-decomposition has a discontinuous per-element map (its Theorem 3.1).
- The source also treats sets of fixed size whose elements lie in a compact subset of $\mathbb{R}$, where the per-element map can be taken continuous and the output map is continuous (its Theorem 7), and states the approximation result for elements in a compact subset of $\mathbb{R}^d$ (its Theorem 9).
- The construction assumes that a set has no repeated elements; on multisets the sum no longer names the set, and the extension to multisets in [[wagstaff2019limitations]] gives up infinite sets (its Appendix A.3).
