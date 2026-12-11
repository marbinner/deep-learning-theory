---
type: assumption
summary: The batch of a gradient step is below the input dimension raised to the leap index of the target, by a power of the dimension.
axis: regime
source: "[[dandi2023how]]"
locator: "Theorem 4, Section 3.3"
review: draft
---

The input dimension $d$ grows and the batch of the gradient step is below the dimension raised to the [[Leap index|leap index]] $q$ of the target, by any power of the dimension:

$$n = O(d^{q - \delta}) \quad \text{for some } \delta > 0.$$

```quote
Let $\ell$ be the leap index of $f^{\star}$ (3), and assume that $n=\mathcal{O}(d^{\ell-\delta})$ for some $\delta>0$.
```

> [!notation]
> - $q$ — the leap index of the target.
> - $\delta$ — the exponent by which the batch falls short of the dimension to the leap index.

## Remarks

- The source writes the leap index as `\ell`; this note writes $q$, because $\ell$ is the loss in this wiki's notation.
- The condition is the negative counterpart of [[Sample size at least the dimension to the leap index]]: neither implies the other, and the two cover the two sides of the threshold that the leap index sets.
- The source states the bound for a batch $n$ and a width $m$ that both grow, with a failure probability that falls faster than any power of $d$; the width enters only through that probability, so this note keeps the condition to the sample size.
