---
type: assumption
summary: "The estimator is the wavelet series estimator of the source: a truncated series expansion in a compactly supported wavelet basis with empirical coefficients and an arbitrary truncation index set."
axis: algorithm
source: "[[schmidt2020nonparametric]]"
locator: "Section 5, estimator (15)"
review: draft
---

The estimator is a truncated series expansion in a compactly supported wavelet basis: the empirical wavelet coefficients of the sample multiply the wavelets, and the sum runs over an arbitrary subset of the index set, the truncation.

```quote
More generally, we study estimators of the form [...] for an arbitrary subset $I\subset\Lambda\times\ldots\times\Lambda$.
```

## Remarks

- The condition names the estimator family of the wavelet suboptimality result [[Wavelet series estimators are suboptimal on a single-index target]]: the source states its Theorem 4 for estimators of this form, with empirical coefficients and an arbitrary truncation index set.
- The condition says nothing about how the truncation is chosen; the source's theorem holds for every index set.