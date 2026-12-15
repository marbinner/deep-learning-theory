---
type: assumption
summary: The exploration bonus of the optimistic model-based base algorithm upper bounds its transition-estimation error with high probability at every step.
axis: algorithm
source: "[[howson2021optimism]]"
locator: "Assumption 1"
about: ["[[Credit assignment with delayed rewards]]"]
review: draft
---

At every episode $k$, step within the episode and state-action pair, the exploration bonus of the optimistic model-based base algorithm upper bounds the estimation error of its transition model when evaluated against the optimal value function, with probability at least $1-\delta$. In symbols, the bonus is at least the inner product of the estimated minus true transition probabilities with the optimal next-step value.

```quote
#### Assumption 1 .

The exploration bonus upper bounds the estimation error with high probability. Mathematically: $\beta_{kh}^{+}(s,a)\geq\langle(\hat{P}_{kh}-P_{h})(\cdot|s,a),V^{*}_{h+1}(\cdot)\rangle$ for all time-steps, with probability $1-\delta$.
```

> [!notation]
> - $h$ — a step within an episode.
> - $s$, $a$ — a state and an action.
> - $\delta$ — the failure probability of the optimistic guarantee.
> - $\beta_{kh}^{+}$, $\hat{P}_{kh}$, $P_h$, $V_h^{\star}$ — the exploration bonus, estimated transition kernel, true transition kernel and optimal value function at episode $k$ and step $h$.

## Remarks

- The source says this assumption captures value-optimistic algorithms and model-optimistic algorithms whose bonuses imply it ([[howson2021optimism]], Section 2.1).
- It is a condition on the algorithm's optimism, not on the delay distribution, which is the separate assumption [[Feedback delays are independent and identically distributed with finite mean]].
