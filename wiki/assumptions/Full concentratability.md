---
type: assumption
summary: "Every discounted state-action distribution induced by some policy is bounded by a finite concentration constant times the batch data distribution."
axis: data
source: "[[chen2019information]]"
locator: "Assumption 1"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

A data distribution $\mu$ over $\mathcal{S}\times\mathcal{A}$ satisfies **full concentratability** for a [[Discounted Markov decision process]] when there is a finite constant $C$ such that for every admissible distribution $\nu$ over $\mathcal{S}\times\mathcal{A}$ (a distribution of a state-action pair reached by following some, possibly non-stationary and stochastic, policy from the initial state distribution) and every state-action pair $(s,a)$,

$$\nu(s,a)\leq C\,\mu(s,a).$$

```quote
#### Assumption 1 (Concentratability coefficient) .

We assume that there exists $C<\infty$ s.t. for any admissible $\nu$,

$$\forall(s,a)\in\mathcal{S}\times\mathcal{A},~\frac{\nu(s,a)}{\mu(s,a)}\leq C.$$
```

> [!notation]
> - $\mu$ — the data distribution over state-action pairs.
> - $\nu$ — an admissible distribution over state-action pairs, induced by some policy at some step.
> - $C$ — the concentratability coefficient of `\mu`: the smallest constant bounding every admissible occupancy by `\mu`.
> - $\mathcal{S}$ — the finite state space.
> - $s$ — a state of the MDP.
## Remarks

- This is the uniform-over-policies coverage condition that [[Single-policy concentrability]] weakens to one comparator policy, and that [[Feature covariance coverage along the optimal trajectory]] replaces by a feature-space condition.
- The source notes that $C$ being finite is necessary only in the sense of its lower bound: with no restriction on the MDP dynamics, even a favorable data distribution and exact realizability and completeness do not give polynomial sample complexity (Theorem 4 of [[chen2019information]]).
- An assumption that $\mu(s,a)=0$ outside a subset has no effect on this inequality when $\nu$ also vanishes there; when $\nu(s,a)>0$ but $\mu(s,a)=0$, the ratio is infinite and the condition fails.