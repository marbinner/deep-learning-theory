---
type: definition
kind: property
summary: "The condition that the optimal action-value function of the MDP belongs to the value-function class."
axis: architecture
source: "[[chen2019information]]"
locator: "Assumption 2"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

**Value-function realizability** is the condition that the optimal action-value function $Q^\star$ of a [[Discounted Markov decision process]] belongs to a value-function class $\mathcal{F}$: $Q^\star\in\mathcal{F}$.

```quote
Next, we introduce the assumption on the representation power of $\mathcal{F}$ and $\mathcal{G}$.

#### Assumption 2 (Realizability) .

$Q^{\star}\in\mathcal{F}$.
```

> [!notation]
> - $\mathcal{G}$ — the auxiliary class of Bellman backups.

## Remarks

- The source uses a second class $\mathcal{G}$ in its Bellman-completeness condition; realizability concerns only the optimal action-value function and the class $\mathcal{F}$.
- The source says realizability is monotone in the function class: adding functions to $\mathcal{F}$ never hurts it. In its finite-class analysis it also defines the approximate violation `\varepsilon_{\mathcal{F}}` as the squared distance of the best class member to its Bellman backup.