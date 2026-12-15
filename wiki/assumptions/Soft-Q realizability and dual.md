---
type: assumption
summary: "The soft optimal action-value function and its Lagrange multiplier both belong to their respective bounded function classes."
axis: architecture
source: "[[uehara2023offline]]"
locator: "Assumptions 3 and 4"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

For a temperature $\alpha>0$ and behavior policy $\beta$ in a [[Discounted Markov decision process]], let $q_\alpha^\star$ be the optimal soft action-value function and $l_\alpha^\star$ its Lagrange multiplier. **Soft-Q realizability and dual** holds when $q_\alpha^\star\in\mathcal{Q}$, the dual function $l_\alpha^\star\in\mathcal{Z}$, and every $Q\in\mathcal{Q}$ and $z\in\mathcal{Z}$ is bounded by $U_{\mathcal{Q}}$ and $U_{\mathcal{Z}}$ respectively.

```quote
#### Assumption 3 (Realizability of soft Q-function) .

Suppose $q^{\star}_{\alpha}\in\mathcal{Q}$ and $\|q\|_{\infty}\leq B_{\mathcal{Q}}\,\forall q\in\mathcal{Q}$.

#### Assumption 4 (Realizability of Lagrange multiplier) .

Suppose $l^{\star}_{\alpha}\in\mathcal{L}$ and $\|l\|_{\infty}\leq B_{\mathcal{L}}\,\forall l\in\mathcal{L}$.
```

> [!notation]
> - $\alpha$ — the temperature of the entropy regularization.
> - $q_\alpha^\star$ — the optimal soft action-value function at temperature `\alpha`.
> - $l_\alpha^\star$ — the Lagrange multiplier (dual function) of the constrained soft-Q problem.
> - $Q$ — a candidate action-value function in the class Q.
> - $\mathcal{Q}$ — the class of candidate action-value functions.
> - $U_{\mathcal{Q}}$ — the bound on `\lvert Q\rvert` for `Q\in\mathcal{Q}`
> - $\beta$ — the behavior policy that collected the batch.
> - $\mathcal{Z}$ — the class of dual functions.
> - $z$ — a candidate dual function in the class Z.

## Remarks

- The source writes the dual function variable as `l`; this note writes it $z$, because $\ell$ is the loss on one example.
- No Bellman completeness is required: only the target soft action value and its dual need lie in the classes (compare [[Bellman completeness]] and [[Q-function realizability and dual]]).
- The source notes that the bounds can be taken as the reward bound over one minus the discount factor, and the second bound times the density ratio, but arbitrary finite bounds are allowed.