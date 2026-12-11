---
type: assumption
summary: The empirical risk of the estimator is within a stated gap of the minimum empirical risk over the network class, of the order of the compositional rate times the depth times a squared logarithm of the sample size.
axis: objective
source: "[[schmidt2020nonparametric]]"
locator: "Theorem 1"
review: draft
---

The estimator's empirical risk is within the stated gap of the minimum empirical risk over the network class, and the gap is of the order of the compositional rate times the depth times a squared logarithm of the sample size: the prediction error bound of the upper-bound result holds in this regime, and in the complementary regime the prediction error is of the same order as the gap.

```quote
There exist constants $C,C^{\prime}$ only depending on $q,\mathbf{d},\mathbf{t},\bm{\beta},F,$ [...] In order to minimize the rate $\phi_{n}L\,\log^{2}n,$ the best choice is to choose $L$ of the order of $\log_{2}n.$
```

## Remarks

- The condition is the regime in which the upper bound of the source's Theorem 1 holds as stated: the source states the two bounds of Theorem 1 under the gap condition and its complement, and an empirical risk minimizer has gap zero by definition, so its corollary applies to it.
- The source states the gap with its own letters; the upper-bound result writes the gap and the compositional rate with letters of its own, and this note takes those letters from that result.