---
type: assumption
summary: "The learning rate of one-pass SGD is below a bound that shrinks with the length of the run, with the risk reached at its end, and with the dimension times the noise variance."
axis: algorithm
source: "[[tsiolis2026sgd]]"
locator: "Theorem 4.1, Eq. (4.1)"
review: draft
---

For a run of effective length $T$ and a failure probability $\delta$, the learning rate satisfies

$$\eta \le c \min\left\{ 1,\ \frac{R_T}{T(1+T)},\ \frac{\delta \min\{R_T, R_T^2\}}{(1 + \sigma^2 d)\, T} \right\},$$

where $c$ is a small constant and $R_T$ is the population cross-entropy that gradient flow reaches at time $T$.

```quote
If, for a sufficiently small constant $c>0$, $$\eta\leq c\min\left\{1,\frac{\mathcal{R}(\bm{W}(T))}{T(1+T)},\frac{\delta\min\{\mathcal{R}(\bm{W}(T)),\mathcal{R}(\bm{W}(T))^{2}\}}{(1+\sigma^{2}d)T}\right\},$$ (4.1) then there exist $0<c_{1}<c_{2}$ such that, with probability at least $1-\delta$, for $n\leq T/\eta$
```

> [!notation]
> - $T$ — the length of the run in effective time: the learning rate times the number of steps.
> - $\delta$ — the probability with which the conclusion is allowed to fail.
> - $c$ — a small constant.

## Remarks

- The second term controls the error of taking discrete steps, and the third the noise of single examples.
- On inputs of a lower dimension the bound uses that dimension in place of $d$ (Theorem 4.3).
