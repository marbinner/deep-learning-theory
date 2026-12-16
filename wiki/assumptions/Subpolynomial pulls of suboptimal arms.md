---
type: assumption
summary: "For every set of Bernoulli reward distributions, every suboptimal arm is played o(T^a) times in expectation for every a > 0."
axis: algorithm
source: "[[bubeck2012regret]]"
locator: "Chapter 2, Theorem 3.3"
review: draft
---

A bandit algorithm playing a [[Stochastic multi-armed bandit (definition)]] satisfies the **subpolynomial-pull condition** if, for every set of Bernoulli reward distributions, every arm $i$ with $\Delta_i>0$, and every $a>0$, the expected number of plays $\mathbb{E}[k_i(T)]$ of arm $i$ in the first $T$ rounds is $o(T^a)$ as $T\to\infty$, with $\Delta_i$ and $k_i(T)$ as in [[Pseudo-regret of a bandit algorithm]].

```quote
Consider a strategy that satisfies $\mathbb{E}\,T_{i}(n)=o(n^{a})$ for any set of Bernoulli reward distributions, any arm $i$ with $\Delta_{i}>0$, and any $a>0$.
```

> [!notation]
> - $a$ — the exponent in the subpolynomial bound on the expected number of plays.

## Remarks

- The source writes the horizon as `n`; this note writes $T$.
- The condition is part of the hypothesis of the distribution-dependent lower bound of the survey ([[bubeck2012regret]], Theorem 3.3), together with [[Bernoulli reward distributions]].
