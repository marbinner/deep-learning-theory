---
type: assumption
summary: "The generalization errors compared by the lemma are taken in the infinite-data (population) limit, with the sample size tending to infinity first."
axis: regime
source: "[[wortsman2026random]]"
locator: "Lemma 4.1"
review: draft
---

The comparison is in the infinite-data (population) limit: the generalization errors of the masked self-supervised ridge predictor and of PCA are the population risks obtained as the sample size tends to infinity.

```quote
We first answer this question in the classical limit $n\to\infty$.
[...]
Let $L(\mathrm{SSR})$ denote the infinite-data generalization error in eq. 2.3 for Self-Supervised Ridge Regression, and $L(\mathrm{PCA}_{p})$ denote the infinite-data generalization error for PCA with $p$ directions.
```

## Remarks

- The lemma is an infinite-data statement for any values of the spike strength, ridge penalty and number of PCA directions; finite-sample behaviour is studied separately in [[wortsman2026random]].
