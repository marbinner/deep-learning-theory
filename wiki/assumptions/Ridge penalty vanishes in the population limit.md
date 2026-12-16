---
type: assumption
summary: "The ridge penalty of the masked self-supervised predictor tends to zero in the population comparison with PCA."
axis: objective
source: "[[wortsman2026random]]"
locator: "Proposition 2"
review: draft
---

In the population comparison between the [[Masked self-supervised ridge predictor|self-supervised ridge predictor]] and PCA, the ridge penalty tends to zero, $\lambda \to 0^+$, after taking the infinite-data limit of the generalization error.

```quote
Let $L(\mathrm{SSR})$ and $L(\mathrm{PCA}_{p})$ denote the population limit of the generalization error for self-supervised ridge regression and PCA with $p$ directions, respectively. Let $\gamma:=\frac{p}{d}$. Then, as $d$ grows to infinity and $\lambda\to 0^{+}$, we have
```

> [!notation]
> - $q$ — the number of PCA directions; the source writes `p`.

## Remarks

- The source takes the population limit first and then the ridgeless limit, so the comparison is between the infinite-data risks of the two methods with vanishing penalty.
