---
type: result
summary: "For finite state and action spaces, an exact forward-backward representation exists whenever the representation dimension is at least the number of state-action pairs."
rigor: proved
kind: proposition
provenance: published
source: "[[touati2021learning]]"
locator: "Appendix B.2, Proposition 6, Equation (19)"
assumes: ["[[Discounted Markov decision process]]"]
independent-of: [data, initialization, objective, algorithm, regime]
about: ["[[Generalization across reward functions]]"]
review: draft
---

Let $M$ be a finite [[Discounted Markov decision process]] with state space $\mathcal{S}$, action space $\mathcal{A}$ and discount factor $\gamma\in(0,1)$. Let $\rho$ be any measure on $\mathcal{S}\times\mathcal{A}$ with $\rho(s,a)>0$ for every state-action pair, and let the representation dimension satisfy $m\geq\lvert\mathcal{S}\rvert\lvert\mathcal{A}\rvert$. Then there exist functions $F:\mathcal{S}\times\mathcal{A}\times\mathbb{R}^m\to\mathbb{R}^m$ and $B:\mathcal{S}\times\mathcal{A}\to\mathbb{R}^m$ such that, for $g_\zeta(s)\in\arg\max_a F(s,a,\zeta)^\top\zeta$, the product $F(s,a,\zeta)^\top\Upsilon(s',a')$ equals the successor density of $g_\zeta$ with respect to $\rho$ for every $\zeta$ and every pair of state-action pairs.

```quote
#### Proposition 6 (Existence of an exact $FB$ representation for finite
state spaces) .

Assume that the state and action spaces $S$ and $A$ of an MDP are finite.
Let $Z={\mathbb{R}}^{d}$ with $d\geq\#S\times\#A$. Let $\rho$ be any measure
on $S\times A$, with $\rho(s,a)>0$ for any $(s,a)$.

Then there exists $F\colon S\times A\times Z\to Z$ and $B\colon S\times A\to Z$, such that $F^{\!\top}\!B$ is equal to the successor state density
of $\pi_{z}$ with respect to $\rho$:

$$F^{\!\top}\!(s,a,z)B(s^{\prime},a^{\prime})=\sum_{t\geq 0}\gamma^{t}\frac{\Pr\nolimits((s_{t},a_{t})=(s^{\prime},a^{\prime})\mid s_{0}=s,\,a_{0}=a,\,\pi_{z})}{\rho(s^{\prime},a^{\prime})}$$

(19)

for any $z\in Z$ and any state-actions $(s,a)$ and $(s^{\prime},a^{\prime})$, where
$\pi_{z}$ is defined as in Definition 1 by $\pi_{z}(s)=\argmax_{a}F(s,a,z)^{\!\top}\!z$.
```

> [!notation]
> - $\rho$ — a positive measure on state-action pairs.
> - $\zeta$ — a task weight vector in the representation space.
> - $F$ — the forward map of the representation.
> - $\Upsilon$ — the backward map of the representation.
> - $g_\zeta$ — the greedy policy associated with task weight $\zeta$.

## Proof

The source constructs the representation from the discounted state-action successor measure of an optimal policy for each possible state-action reward and exposes it through $F$ and $B$, with $m$ at least the number of state-action pairs.

## Remarks

- The source notes the bound $\lvert\mathcal{S}\rvert\lvert\mathcal{A}\rvert$ can be an overestimate: for goal-reaching on an $n$-dimensional toric grid, a representation of dimension $2n$ is enough for optimal policies to every target.
- Solutions are not unique: multiplying $F$ by an invertible matrix and $B$ by its inverse transpose gives another representation.
