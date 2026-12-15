---
type: assumption
summary: "A class of MDP models that share the state and action spaces contains the true MDP."
axis: architecture
source: "[[chen2019information]]"
locator: "Corollary 6"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

A model class $\mathcal{M}$ of [[Discounted Markov decision process|discounted Markov decision processes]] with common state space $\mathcal{S}$, action space $\mathcal{A}$ and discount factor $\gamma$ satisfies **model realizability** when the true MDP $M$ belongs to $\mathcal{M}$, so that the true transition kernel and reward, and hence the true optimal policy, are represented by the class.

```quote
Let $D=\{(s,a,r,s^{\prime})\}$ be a dataset with sample size $|D|=n$, $C$ as defined in Assumption 1, and $\mathcal{M}$ a model class that realizes the true MDP $M$, i.e., $M\in\mathcal{M}$.
```

> [!notation]
> - $\mathcal{M}$ — the class of candidate MDP models.
> - $M$ — the true MDP, a member of `\mathcal{M}`.
> - $\mathcal{S}$ — the finite state space.
> - $D$ — the batch dataset of transitions.
> - $C$ — the concentratability coefficient of the data distribution.
## Remarks

- The source states this condition in Corollary 6 as the only representation condition needed by its information-theoretic batch model-based algorithm, which builds the value class $\{Q^\star_{M'}:M'\in\mathcal{M}\}$ and the Bellman-backup class from $\mathcal{M}$, obtaining Bellman completeness for free.
- It is a condition on the model class, not on a value-function class, and is different from [[Value-function realizability]] and [[Bellman completeness]] for a class of action-value functions.