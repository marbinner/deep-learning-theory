---
type: conjecture
summary: "There is a family of MDPs whose optimal value functions form a realizable class such that no algorithm given that class and only value-profile access to states has polynomial sample complexity."
status: open
provenance: published
source: "[[chen2019information]]"
locator: "Conjecture 8"
assumes: ["[[Discounted Markov decision process]]", "[[Value-function realizability]]"]
independent-of: [data, initialization, objective, algorithm, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

There exists a family $\mathcal{M}$ of finite [[Discounted Markov decision process|discounted Markov decision processes]] sharing the same state space $\mathcal{S}$, action space $\mathcal{A}$ and discount factor $\gamma$, such that an algorithm taking the class $\mathcal{F}=\{Q^\star_{M'}:M'\in\mathcal{M}\}$ as input, satisfying [[Value-function realizability]] for every member of $\mathcal{M}$, and accessing states only through their value profiles $\{f(s,a):f\in\mathcal{F},a\in\mathcal{A}\}$, cannot have sample complexity polynomial in $1/(1-\gamma)$, $C$, $\log\lvert\mathcal{F}\rvert$, $1/\varepsilon$ and $1/\delta$.

```quote
#### Conjecture 8 .

There exists a family of MDPs $\mathcal{M}$ that share the same $\mathcal{S}$, $\mathcal{A}$, and $\gamma$, such that: any algorithm with $\mathcal{F}=\{Q_{M^{\prime}}^{\star}:M^{\prime}\in\mathcal{M}\}$ as input that can only access states via value profiles cannot have poly($\tfrac{1}{1-\gamma},C,\ln|\mathcal{F}|,\tfrac{1}{\epsilon},\tfrac{1}{\delta}$) sample complexity.
```

> [!notation]
> - $\mathcal{M}$ — the family of hard MDPs whose optimal value functions form the class `\mathcal{F}`.
> - $\mathcal{S}$ — the finite state space.
> - $\gamma$ — the discount factor.
> - $Q^\star_M$ — the optimal action-value function of the MDP `M`.
> - $s$ — a state of the MDP.
> - $a$ — an action available at a state.
> - $\varepsilon$ — the suboptimality tolerance
> - $C$ — the concentratability coefficient of the data distribution.
> - $\delta$ — the failure probability, in the open interval from zero to one.

## Remarks

- The source introduces value profiles to formalize that an algorithm is value-based and cannot recover the state identity from an observation or run a model-based method: the learner queries $f(s,a)$ for every $f\in\mathcal{F}$ and $a\in\mathcal{A}$ but is not given $s$ itself (Section 5.1).
- The source states that it could not prove this lower bound, and reports that two standard lower-bound styles fail: an exponential-sized model family can be learned by an information-theoretic model-based algorithm under [[Batch model-based reinforcement learning needs only model realizability and full coverage]], and a naive tabular construction with uniform data is easy even with value-profile access (Proposition 7 of the source). The source therefore states the conjecture and says it remains open.
- The source notes that even if the conjecture is true, it would not imply that [[Bellman completeness]] is necessary, only that realizability alone is insufficient; other conditions on the class or other function classes might also break the hardness (Section 6).