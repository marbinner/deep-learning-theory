---
type: assumption
summary: The empirical distribution is that of n examples drawn independently and identically from the underlying distribution.
axis: data
source: "[[zhang2017discrimination]]"
locator: "Theorem 3.1"
review: draft
---

The empirical distribution $\hat\mu_n$ is the [[Empirical distribution of a finite sample|uniform distribution on n examples]] drawn independently from $\mu$.

```quote
Let $\hat{\mu}_{m}$ be an empirical measure of an i.i.d. sample of size $m$ drawn from $\mu$.
```

> [!notation]
> - $\mu$ — a probability distribution on $\mathbb{R}^d$.
> - $\hat\mu_n$ — the empirical distribution of $n$ independent draws from $\mu$.

## Remarks

- The source writes the sample size as `m`; this wiki writes it $n$, as the notation registry fixes $n$ for the number of training examples.
- The same condition is used for the samples from each of two distributions in [[arora2017generalization]], which writes `\hat{\mu}` and `\hat{\nu}` with sample size `m`, and in [[ji2018minimax]], which writes `\hat{\mu}_n` and `\hat{\nu}_m`.
