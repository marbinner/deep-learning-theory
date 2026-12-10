---
type: assumption
summary: Each source task has many more samples than the input dimension, the target task has fewer samples than a source task, and the representation is narrower than both the input and the number of tasks.
axis: regime
source: "[[du2021fewshot]]"
locator: "Theorem 4.1"
review: draft
---

The representation has $m$ features with $2m \le \min\{d, T\}$, and the sample sizes satisfy

$$n \gg \rho^4\left(d + \log\frac{T}{\delta}\right), \qquad n_0 \gg \rho^4\left(m + \log\frac{1}{\delta}\right), \qquad \zeta\, n \ge n_0,$$

for a failure probability $\delta \in (0,1)$, where $\rho$ is the subgaussian parameter of the whitened inputs and $\zeta$ is the constant of [[Covariance dominance of the source tasks]].

```quote
we further assume $2k\leq\min\{d,T\}$ and that the sample sizes in source and target tasks satisfy $n_{1}\gg\rho^{4}(d+\log\frac{T}{\delta})$, $n_{2}\gg\rho^{4}(k+\log\frac{1}{\delta})$, and $cn_{1}\geq n_{2}$.
```

> [!notation]
> - $n_0$ — the number of fresh samples from the new task.
> - $\rho$ — the subgaussian parameter of the whitened inputs.
> - $\delta$ — the failure probability of the bound.

## Remarks

- The source writes the number of features as `k` and the constant of covariance dominance as `c`; this note writes $m$ and $\zeta$.
- The condition says that the source tasks are in the many-samples regime and the target task in the few-samples regime. It is what makes the rate fast in $n T$: the target term $m/n_0$ dominates the bound only when $n_0$ is small against $n$.
