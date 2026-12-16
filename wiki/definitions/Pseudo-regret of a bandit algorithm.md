---
type: definition
kind: quantity
summary: "The expected loss of a bandit algorithm against the best arm's mean reward over T rounds, equal to the sum of the gaps times the expected plays of each arm."
source: "[[bubeck2012regret]]"
locator: "Chapter 2, Eq. (5) and the paragraph after it"
review: draft
---

For a [[Stochastic multi-armed bandit (definition)]] with mean rewards $\mu_1,\dots,\mu_N$ and largest mean $\mu^\star = \max_{i=1,\dots,N}\mu_i$, the **pseudo-regret** after $T$ rounds of a bandit algorithm that plays arms $A_1,\dots,A_T$ is

$$\overline{R}_T = T\mu^\star - \mathbb{E}\sum_{t=1,\dots,T} \mu_{A_t} = \sum_{i=1}^N \Delta_i \, \mathbb{E}[k_i(T)],$$

where $\Delta_i = \mu^\star - \mu_i$ is the suboptimality gap of arm $i$ and $k_i(t)$ is the number of plays of arm $i$ in the first $t$ rounds.

```quote
We focus here on the pseudo-regret, which is defined as

$$\overline{R}_{n}=n\mu^{*}-\mathbb{E}\sum_{t=1}^{n}\mu_{I_{t}}~.$$

(5)

[...]

In the following we also use a different formula for the pseudo-regret. Let $T_{i}(s)=\sum_{t=1}^{s}\mathds{1}_{I_{t}=i}$ denote the number of times the player selected arm $i$ on the first $s$ rounds. Let $\Delta_{i}=\mu^{*}-\mu_{i}$ be the suboptimality parameter of arm $i$. Then the pseudo-regret can be written as:

$\displaystyle\overline{R}_{n}=\left(\sum_{i=1}^{K}\mathbb{E}\,T_{i}(n)\right)\mu^{*}-\mathbb{E}\sum_{i=1}^{K}T_{i}(n)\mu_{i}=\sum_{i=1}^{K}\Delta_{i}\,\mathbb{E}\,T_{i}(n)~.$
```

> [!notation]
> - $\overline{R}_T$ — the pseudo-regret after $T$ rounds.
> - $\mu^\star$ — the largest mean reward among the arms.
> - $\Delta_i$ — the suboptimality gap of arm $i$: $\mu^\star - \mu_i$.

## Remarks

- The source writes the horizon as `n`, the number of arms as `K`, the chosen arm as `I_t`, the best mean as `\mu^{*}`, the gap as `\Delta_{i}` and the play count as `T_{i}(s)`; this note writes them $T$, $N$, $A_t$, $\mu^\star$, $\Delta_i$ and $k_i(t)$.
- The source distinguishes pseudo-regret from the expected regret against the arm that turns out best on the realized rewards and notes that pseudo-regret is the smaller of the two (Chapter 1). The expected regret of [[agrawal2011analysis]] is written as a sum over the arms of each gap times the expected number of its plays, which is the same quantity as the pseudo-regret above (Section 1.1).
- The suboptimality gap $\Delta_i$ is non-negative, and only the arms with $\Delta_i>0$ contribute to the sum.
