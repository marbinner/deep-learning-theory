---
type: assumption
summary: The input dimension grows to infinity as a fixed power of the sample size, with the power between zero and one.
axis: regime
source: "[[liang2020multiple]]"
locator: "Section 1 and Section 2.1, Eq. (5)"
review: draft
---

The sample size and the input dimension go to infinity together, with the input dimension a fixed power of the sample size,

$$d = n^{\kappa}, \qquad \kappa \in (0,1),$$

where the exponent $\kappa$ is held fixed as $n$ grows. For an integer $\iota \ge 1$, the exponent lies in the interval $[1/(\iota+1), 1/\iota)$ exactly when $\iota < \log n / \log d < \iota+1$.

```quote
The present paper aims to paint a more comprehensive picture, studying the performance of the minimum-norm interpolants in a general scaling regime $d\asymp n^{\alpha}$, $\alpha\in(0,1)$.
[...]
For any integer $\iota\geq 1$, consider $d=n^{\alpha}$ where $\alpha\in[\frac{1}{\iota+1},\frac{1}{\iota}).$
```

> [!notation]
> - $\kappa$ — the exponent of the sample size that gives the input dimension, $d = n^\kappa$.
> - $\iota$ — a positive integer: the interval of exponents in which the dimension grows as the $\iota$-th power of the sample size.

## Remarks

- This is the regime in which the risk bound of [[liang2020multiple]] changes from one power of $n$ to another; it is not the proportional regime, in which $d/n$ tends to a constant.
- The source writes the dimension as $d$ and the sample size as $n$, as the wiki does.
