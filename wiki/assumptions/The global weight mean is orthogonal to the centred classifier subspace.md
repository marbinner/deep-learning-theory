---
type: assumption
summary: The mean of the last-layer classifier rows is orthogonal to the subspace spanned by the centred classifier rows.
axis: trajectory
source: "[[liu2026glitching]]"
locator: "Proposition 3.6, Section 3.2"
review: draft
---

The global weight mean $\bar w = \frac{1}{C}\sum_{k=1}^{C} w_k$ is orthogonal to the subspace spanned by the centred classifier rows $w_k - \bar w$, where $w_k$ is row $k$ of the last-layer classifier and $C$ is the number of classes.

```quote
Assume the model satisfies NC1, NC2, and NC3′, and that $\bm{W}_{G}$ is orthogonal to
the classification subspace ($\bm{W}_{G}\perp\text{span}\{\bm{W}_{k}^{*}\}$).
```

> [!notation]
> - $\bar w$ — the mean of the classifier rows over the $C$ classes, $\frac{1}{C}\sum_{k=1}^{C} w_k$.
> - $C$ — the number of classes.

## Remarks

- Proposition 3.6 assumes this orthogonality together with NC1, NC2 and NC3′, and Theorem 3.7 assumes the geometric conditions of Proposition 3.6. The source's proof of Theorem 3.7 also invokes the orthogonality to project the feature gradient onto the global weight mean (Appendix C.2 and Appendix C.3).
