---
type: assumption
summary: "Every policy's action-value function, not only the optimal one, belongs to the value-function class for every MDP in the family."
axis: architecture
source: "[[foster2022barriers]]"
locator: "Section 2.1.4; Theorem 1.1"
uses: ["[[Discounted Markov decision process]]"]
implies: ["[[Value-function realizability]]"]
review: draft
---

For a family $\mathcal{M}$ of [[Discounted Markov decision process|discounted Markov decision processes]] sharing the same state space, action space and discount factor and a value-function class $\mathcal{F}$, **all-policy realizability** holds when $Q_M^g\in\mathcal{F}$ for every MDP $M\in\mathcal{M}$ and every policy $g$.

```quote
It follows that by choosing $\mathcal{F}:=\{f_{1},f_{2}\}$, all-policy realizability holds for all $M\in\mathcal{M}$. Note that the all-policy realizability condition ($Q_{M}^{\pi}\in\mathcal{F}$ for all $M\in\mathcal{M}$ and for all policies $\pi$) is substantially stronger than the standard realizability condition ($Q^{\star}_{M}\in\mathcal{F}$ for all $M\in\mathcal{M}$), as it requires $Q^{\pi}\in\mathcal{F}$ for every policy rather than just for $\pi^{\star}$.
```

> [!notation]
> - $\mathcal{M}$ — the family of MDPs.
> - $Q_M^g$ — the action-value function of policy $g$ in the MDP $M$.

## Remarks

- All-policy realizability implies [[Value-function realizability]], which asks only that the optimal action-value function belong to $\mathcal{F}$.
- [[foster2022barriers]] states that in its lower-bound construction the action-value function of every policy equals the optimal one, so requiring all-policy realizability makes its hardness result stronger than requiring standard realizability.
