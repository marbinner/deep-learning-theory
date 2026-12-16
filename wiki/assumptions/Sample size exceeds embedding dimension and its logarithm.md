---
type: assumption
summary: The number of training sequences is larger than the embedding dimension and than the natural logarithm of twice the embedding dimension.
axis: regime
source: "[[trauger2023sequence]]"
locator: "Theorem 4.1"
review: draft
---

The number of training sequences satisfies

$$n>d\qquad\text{and}\qquad n>\log(2d),$$

where $d$ is the embedding dimension of the Transformer.

```quote
Suppose we also have the norm restrictions above, have $W_{QK}$ meet the covering norm restrictions, and have $m>d$ and $m>\ln(2d)$.
```

## Remarks

- The source writes the number of training sequences as `m` and the natural logarithm as `\ln`; this note writes $n$ and $\log$ as the wiki does. Both inequalities appear in the statement of Theorem 4.1 of [[trauger2023sequence]]. The condition $n>\log(2d)$ is used to select the minimizing scale in Dudley's entropy integral for the single-layer bound, while $n>d$ meets the hypothesis `N >= d` of Lemma 3.6 when that covering bound is applied to the $n$ sample sequences.
- It is a condition on the relative size of the sample and the embedding dimension, not on the architecture's hidden dimension, which the source calls `k` and this note writes $m$.
