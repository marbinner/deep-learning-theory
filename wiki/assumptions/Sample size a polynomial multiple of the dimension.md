---
type: assumption
summary: The number of samples is a factor of the dimension that grows or shrinks at most polynomially.
axis: regime
source: "[[benarous2021online]]"
locator: "Theorem 1.3"
review: draft
---

The number of samples is $n = \alpha_d d$, where the factor $\alpha_d$ grows at most polynomially in the dimension $d$. The factor may tend to zero, to a constant or to infinity; the statements that hold under this condition give the thresholds of $\alpha_d$ at which online SGD recovers the parameter or fails to.

```quote
Suppose that Assumptions A and B hold and that the population loss has information exponent $k$. Let $M=\alpha_{N}N$ with $\alpha_{N}$ growing at most polynomially in $N$.
```

> [!notation]
> - $\alpha_d$ — the number of samples per dimension, $\alpha_d = n/d$.

## Remarks

- The source writes the number of samples `M`, the dimension `N` and their ratio `α_N`; this note writes $n$, $d$ and $\alpha_d$.
- The condition fixes only how the number of samples scales with the dimension. It does not say that the ratio converges, so it differs from [[Proportional asymptotics]], and it does not place the sample size in a fixed window of powers, so it differs from [[Sample size below a power of the input dimension]].
