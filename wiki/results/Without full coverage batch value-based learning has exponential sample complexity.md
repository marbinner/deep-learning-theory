---
type: result
summary: "With exact realizability and Bellman completeness but no coverage restriction on the MDP or data, some batch value-based problem has exponential sample complexity."
rigor: proved
kind: theorem
provenance: published
source: "[[chen2019information]]"
locator: "Theorem 4"
assumes: ["[[Discounted Markov decision process]]", "[[Value-function realizability]]", "[[Bellman completeness]]"]
independent-of: [data, initialization, objective, algorithm, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

There exists a family of finite [[Discounted Markov decision process|discounted Markov decision processes]] sharing the same state space, action space and discount factor, together with a value-function class $\mathcal{F}$ satisfying [[Value-function realizability]] for every MDP in the family and an auxiliary class $\mathcal{G}$ satisfying [[Bellman completeness]] for every MDP in the family, such that for every data distribution and every batch algorithm taking $(\mathcal{F},\mathcal{G})$ as input, an adversary can choose an MDP from the family for which the number of samples needed to return an $\varepsilon$-optimal policy is not polynomial in $\lvert\mathcal{A}\rvert$, $1/(1-\gamma)$, $\log\lvert\mathcal{F}\rvert$, $\log\lvert\mathcal{G}\rvert$, $1/\varepsilon$ and $1/\delta$.

```quote
#### Theorem 4 .

There exists a family of MDPs $\mathcal{M}$ (they share the same $\mathcal{S}$, $\mathcal{A}$, $\gamma$), $\mathcal{F}$ that realizes the $Q^{\star}$ of every MDP in the family, and $\mathcal{G}$ that realizes $\mathcal{T}_{M^{\prime}}f$ for any $M^{\prime}\in\mathcal{M}$ and any $f\in\mathcal{F}$, such that: for any data distribution and any batch algorithm with $(\mathcal{F},\mathcal{G})$ as input, an adversary can choose an MDP from the family, such that the sample complexity for the algorithm to find an $\epsilon$-optimal policy cannot be poly($|\mathcal{A}|,\tfrac{1}{1-\gamma},\ln|\mathcal{F}|,\ln|\mathcal{G}|,\tfrac{1}{\epsilon},\tfrac{1}{\delta}$).
```

> [!notation]
> - $\mathcal{G}$ — the auxiliary class of Bellman backups.
> - $\mathcal{A}$ — the finite action space.
> - $\gamma$ — the discount factor.
> - $\mathcal{T}_M$ — the Bellman optimality operator of the MDP `M`.
> - $\mathcal{M}$ — the family of hard MDPs constructed by the source.
> - $\varepsilon$ — the suboptimality tolerance.
> - $\delta$ — the failure probability.
> - $C$ — the concentratability coefficient of the data distribution.

## Proof

The source proves the theorem in Section 4.1 by a complete tree with branching factor $\lvert\mathcal{A}\rvert$ and depth $\lfloor 1/(1-\gamma)\rfloor$: transitions are deterministic, every leaf gives a Bernoulli reward with mean $1/2$ except one optimal leaf with mean $1/2+\varepsilon$. Identifying the optimal leaf requires exploring exponentially many leaves, and the shared deterministic transition dynamics make any fixed data distribution and batch algorithm a special case of an exploration algorithm. The classes $\mathcal{F}$ and $\mathcal{G}$ satisfy realizability and completeness for every MDP in the family by construction.

## Remarks

- For any data distribution on this family, the concentratability coefficient of [[Full concentratability]] is exponential in the horizon, so the theorem does not contradict the polynomial upper bounds that depend on $C$.
- The theorem rules out a polynomial guarantee uniformly over MDPs and data distributions without a coverage condition, even with the most favorable data distribution; it does not say which weaker coverage condition is necessary for a given algorithm.
- [[Batch model-based reinforcement learning needs only model realizability and full coverage]] shows that an information-theoretic algorithm can succeed when a model class realizes the true MDP and full coverage holds, because the value classes built from the model class inherit completeness.