---
type: definition
kind: object
axis: data
summary: "A sequential decision problem with N arms, each giving independent rewards from a fixed unknown distribution on [0, 1]."
source: "[[bubeck2012regret]]"
locator: "Chapter 1, The stochastic bandit problem"
review: draft
---

A **stochastic multi-armed bandit** is a sequential decision problem with $N \ge 2$ arms. Arm $i$ has an unknown probability distribution $\nu_i$ on $[0,1]$. Before each round $t=1,2,\dots,T$ the player chooses an arm $A_t \in \{1,\dots,N\}$, and the environment draws the reward of that play from $\nu_{A_t}$ independently of the past and reveals it. The number of arms $N$ and possibly the horizon $T$ (with $T\ge N$ when the horizon is known) are known, while the distributions $\nu_i$ and their means $\mu_i$ are unknown. The goal is to maximize the total reward obtained over the $T$ rounds.

```quote
In the original formalization of Robbins (1952), which builds on the work of Wald (1947) —see also Arrow et al. (1949), each arm $i=1,\dots,K$ corresponds to an unknown probability distribution $\nu_{i}$ on $[0,1]$, and rewards $X_{i,t}$ are independent draws from the distribution $\nu_{i}$ corresponding to the selected arm.

The stochastic bandit problem

Known parameters: number of arms $K$ and (possibly) number of rounds $n\geq K$.

Unknown parameters: $K$ probability distributions $\nu_{1},\ldots,\nu_{K}$ on $[0,1]$.

For each round $t=1,2,\ldots$

(1)

the forecaster chooses $I_{t}\in\{1,\ldots,K\}$;

(2)

given $I_{t}$, the environment draws the reward $X_{I_{t},t}\sim\nu_{I_{t}}$ independently from the past and reveals it to the forecaster.
```

> [!notation]
> - $N$ — the number of arms.
> - $\nu_i$ — the unknown reward distribution of arm $i$, a probability distribution on $[0,1]$.
> - $\mu_i$ — the mean reward of arm $i$: the expected reward of playing it, fixed but unknown. The source writes it `\mu_i`.
> - $A_t$ — the arm chosen at round $t$.
> - $T$ — the time horizon: the number of rounds of play.

## Remarks

- The source writes the number of arms as `K`, the horizon as `n`, the chosen arm as `I_t`, the reward as `X_{i,t}` and the mean as `\mu_i`; this note writes them $N$, $T$, $A_t$ and $\mu_i$, and names the reward of a play without a symbol because $X$ is the training matrix of the wiki.
- The source states this model for rewards in $[0,1]$; it also describes adversarial and Markovian bandits in Chapter 1, which this note does not define.
