---
type: assumption
summary: The number of samples, the input dimension and the number of features all grow together, each bounded above and below by constants times the sample size.
axis: regime
source: "[[schroder2023deterministic]]"
locator: "Assumption A.10"
models: ["[[Random features model]]"]
review: draft
---

There are constants $0 < c_1 < c_2 < \infty$ such that the number of samples $n$, the input dimension $d$ and the number of features $m$ satisfy

$$c_1 n \le \min\{d, m\} \le \max\{d, m\} \le c_2 n .$$

```quote
#### Assumption A.10 (Proportional regime) .

For some constants $c_{1},c_{2}$,

$$c_{1}n\leq\min\{d,k_{1}\}\leq\max\{d,k_{1}\}\leq c_{2}n,\quad 0<c_{1}<c_{2}<\infty.$$

(71)

For simplicity, we set the variance of the weight matrix to be equal to 1, although the results can be easily extended to arbitrary variance $\Delta$, by scaling the function $\sigma_{1}$.
```

> [!notation]
> - $c_1$ — a positive lower-bound constant independent of the sizes.
> - $c_2$ — a positive upper-bound constant independent of the sizes.

## Remarks

- Unlike the stronger proportional limit in which ratios converge, this condition requires only that all three sizes be bounded above and below by constants times the sample size, so none of them is negligible against the others.
- The source denotes the number of features by $k_1$; this note writes the wiki's symbol $m$ for the number of features.
