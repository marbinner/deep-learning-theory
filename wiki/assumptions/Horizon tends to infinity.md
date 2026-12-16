---
type: assumption
summary: "The number of rounds of the bandit grows without bound, so the statement describes the limit T → ∞."
axis: regime
source: "[[bubeck2012regret]]"
locator: "Chapter 2, Theorem 3.3"
review: draft
---

The number of rounds $T$ of the bandit grows without bound, $T\to\infty$, with the reward distributions fixed. A statement under this condition describes the limiting rate of pseudo-regret and says nothing about a fixed finite horizon.

```quote
Then, for any set of Bernoulli reward distributions the following holds

$$\liminf_{n\to+\infty}\frac{\overline{R}_{n}}{\ln n}\geq\sum_{i\,:\,\Delta_{i}>0}\frac{\Delta_{i}}{\mathrm{kl}(\mu_{i},\mu^{*})}~.$$
```

> [!notation]
> - $T$ — the time horizon: the number of rounds of play.

## Remarks

- The source writes the horizon as `n`; this note writes $T$.
- This is a condition on the regime of the distribution-dependent lower bound ([[bubeck2012regret]], Theorem 3.3), not on the reward distributions, which are instead Bernoulli in that theorem.
