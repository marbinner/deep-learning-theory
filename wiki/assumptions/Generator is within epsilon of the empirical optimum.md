---
type: assumption
summary: The trained generator distribution is within epsilon of the best empirical neural distance attainable by the generator family.
axis: algorithm
source: "[[zhang2017discrimination]]"
locator: "Theorem 3.1"
review: draft
---

Let $\mathcal{Q}$ be the family of generator distributions, let $\hat\mu_n$ be the empirical distribution of the data sample, and let $\nu_n \in \mathcal{Q}$ be the distribution the training returns. Then

$$d_{\mathcal{F}}(\hat\mu_n,\nu_n) \le \inf_{\nu\in\mathcal{Q}} d_{\mathcal{F}}(\hat\mu_n,\nu) + \varepsilon .$$

```quote
Let $\hat{\mu}_{m}$ be an empirical measure of an i.i.d. sample of size $m$ drawn from $\mu$.
Assume $\nu_{m}\in{\mathcal{G}}$ satisfies $d_{{\mathcal{F}}}(\hat{\mu}_{m},\nu_{m})\leq\inf_{\nu\in{\mathcal{G}}}d_{{\mathcal{F}}}(\hat{\mu}_{m},\nu)+\epsilon$.
Then with probability at least $1-\delta$, we have
```

> [!notation]
> - $\mathcal{Q}$ — the family of generator distributions.
> - $\nu_n$ — the generator distribution returned by training.
> - $\mu$ — a probability distribution on $\mathbb{R}^d$.
> - $\hat\mu_n$ — the empirical distribution of $n$ independent draws from $\mu$.
> - $\varepsilon$ — the optimization error of the returned generator.

## Remarks

- The source writes the generator family as `\mathcal{G}`, the returned distribution as `\nu_m`, and the optimization error as `\varepsilon`; this note writes the family as $\mathcal{Q}$, because `\mathcal{G}` denotes the generator distribution in the GAN definition, and writes $\nu_n$ and $\varepsilon$ to match the wiki notation.
- This is a condition on the optimization result, not on the training algorithm: it says that the returned generator is an approximate minimizer of the empirical objective, whatever procedure found it.
