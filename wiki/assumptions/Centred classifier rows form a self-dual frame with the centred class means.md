---
type: assumption
summary: The centred rows of the last-layer classifier align with the centred class means and form a simplex equiangular tight frame (NC3′).
axis: trajectory
source: "[[liu2026glitching]]"
locator: "Definition 3.5, Section 3.2"
review: draft
---

When the global mean of the classifier weights has drifted away from zero, the centred rows $w_k - \bar w$ of the last-layer classifier align with the centred class means $\mu_k - \bar\mu$ and form a simplex equiangular tight frame (NC3′). Here $w_k$ is row $k$ of the classifier, $\bar w$ is their mean over the $C$ classes, $\mu_k$ is the mean feature vector of class $k$, and $\bar\mu$ is the mean of the class means.

```quote
When $\bm{W}_{G}\neq\bm{0}$, the original weights $\bm{W}_{k}$ no longer form an ETF. Instead, the centered weights $\bm{W}_{k}^{*}=\bm{W}_{k}-\bm{W}_{G}$ satisfy the self-duality property, aligning with $\bm{\mu}_{k}^{*}$ and forming an ETF.
```

> [!notation]
> - $\bar w$ — the mean of the classifier rows over the $C$ classes, $\frac{1}{C}\sum_{k=1}^{C} w_k$.
> - $\mu_k$ — the mean feature vector of class $k$.
> - $\bar\mu$ — the mean of the class mean feature vectors over the $C$ classes.
> - $C$ — the number of classes.

## Remarks

- The source introduces NC3′ after Theorem 3.4 shows that the global weight mean drifts: it replaces NC3 with the self-duality of the centred weights. Together with NC1, NC2 and orthogonality of $\bar w$ to the centred classifier rows, it is the geometric condition used in Proposition 3.6 and Theorem 3.7.
