---
type: assumption
summary: "Each arm's reward is a Bernoulli random variable with a fixed unknown mean in [0, 1], independent across plays."
axis: data
source: "[[bubeck2012regret]]"
locator: "Chapter 2, Section 3, first paragraph"
review: draft
---

In a [[Stochastic multi-armed bandit (definition)]], the reward distribution $\nu_i$ of every arm $i$ is a Bernoulli distribution with an unknown mean $\mu_i \in [0,1]$: each play of arm $i$ returns $1$ with probability $\mu_i$ and $0$ otherwise, independently of the past.

```quote
We now show that the result of the previous section is essentially unimprovable when the reward distributions are Bernoulli.
```

## Remarks

- This is the condition of the distribution-dependent lower bound of the survey ([[bubeck2012regret]], Theorem 3.3); it implies rewards bounded in $[0,1]$ as the [[Stochastic multi-armed bandit (definition)|stochastic bandit]] definition requires.
- The survey notes that the lower bound of Lai and Robbins is stated more generally than for Bernoulli distributions ([[bubeck2012regret]], Section 4).
