---
type: assumption
summary: "The decision rule for testing invariance has pointwise asymptotic level for all minimally invariant sets and pointwise asymptotic power for all predictor subsets that are not supersets of a minimally invariant set."
axis: algorithm
source: "[[mogensen2022ancestry]]"
locator: "Theorem 5.2"
review: draft
---

The decision rule for testing whether a predictor subset is invariant has pointwise asymptotic level for all minimally invariant sets, and pointwise asymptotic power for every predictor subset that is not a superset of a minimally invariant set.

```quote
Assume that the decision rule $\phi_{n}$ has pointwise asymptotic level for all minimally invariant sets and pointwise asymptotic power for all $S\subseteq[d]$ such that $S$ is not a superset of a minimally invariant set.
```

> [!notation]
> - $\alpha$ — the nominal significance level.
> - $C$ — the multiple-testing correction factor, $2^d$.

## Remarks

- The source uses this condition in Theorem 5.2 to estimate the union of minimally invariant sets by testing invariance at the corrected level $\alpha C^{-1}$ with $C=2^d$.
- The condition is stronger than the level-only condition used for the coverage guarantee of invariant causal prediction; it requires power against sets that are not supersets of minimally invariant sets.
