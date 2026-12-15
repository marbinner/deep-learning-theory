---
type: assumption
summary: "The discounted occupancy of one comparator policy is bounded by a finite constant times the batch state-action distribution."
axis: data
source: "[[rashidinejad2021bridging]]"
locator: "Definition 1"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

For a policy $g$ of a [[Discounted Markov decision process]] with state-action occupancy $\nu^g(s,a)$ starting from the initial state distribution, the **single-policy concentrability** of $g$ is the smallest constant $C^g$ such that

$$\nu^g(s,a)\leq C^g\,\mu(s,a)\qquad\text{for all }(s,a)\in\mathcal{S}\times\mathcal{A},$$

where $\mu$ is the batch data distribution. For a deterministic stationary optimal policy $g^\star$, the coefficient is written $C^\star=C^{g^\star}$.

```quote
#### Definition 1 (Single policy concentrability) .

Given a policy $\pi$, define $C^{\pi}$ to be the smallest constant that satisfies

$\displaystyle\frac{{d}^{\pi}(s,a)}{\mu(s,a)}\leq C^{\pi},\qquad\forall s\in\mathcal{S},a\in\mathcal{A}.$

(6)
```

> [!notation]
> - $g$ — a policy of the MDP.
> - $\nu^g$ — the normalized discounted state-action occupancy measure induced by `g` from the initial state distribution.
> - $\mu$ — the data distribution over state-action pairs.
> - $C^g$ — the single-policy concentrability of `g`: the smallest constant bounding `\nu^g` by `\mu`.
> - $C^\star$ — the coefficient `C^{g^\star}` of an optimal policy.
> - $\mathcal{S}$ — the finite state space.
> - $s$ — a state of the MDP.
## Remarks

- The source writes the policy as `\pi`, the occupancy as `d^{\pi}` and the coefficient as `C^{\pi}` and `C^{\star}`; this note writes them $g$, $\nu^g$ and $C^g$, because $\pi$ is the circle constant.
- It is weaker than [[Full concentratability]], which bounds the occupancy of every policy, including policies that visit states the data never visit; $C^\star$ only bounds the occupancy of one optimal policy.
- The source restricts the condition to deterministic stationary policies throughout the paper, since an optimal deterministic stationary policy exists in a finite discounted MDP with bounded reward.