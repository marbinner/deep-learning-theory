---
type: result
summary: "An exact forward-backward representation yields an optimal policy and optimal action-value function for every bounded reward by integrating the reward with the backward map."
rigor: proved
kind: theorem
provenance: published
source: "[[touati2021learning]]"
locator: "Section 3, Theorem 2, Equation (3)"
assumes: ["[[Forward-backward representation]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Generalization across reward functions]]"]
review: draft
---

Let $(F,B,(g_\zeta)_{\zeta\in\mathbb{R}^m})$ be a [[Forward-backward representation|forward-backward representation]] of a discounted reward-free MDP with respect to a measure $\rho$ on state-action pairs. For any bounded reward $r:\mathcal{S}\times\mathcal{A}\to\mathbb{R}$, define

$$\zeta_r=\int_{\mathcal{S}\times\mathcal{A}}r(s,a)\Upsilon(s,a)\,\rho(\mathrm{d}s,\mathrm{d}a),$$

assuming the integral exists. Then $g_{\zeta_r}$ is an optimal policy for reward $r$, and the optimal action-value function for $r$ is $Q^\star(s,a)=F(s,a,\zeta_r)^\top\zeta_r$.

```quote
#### Theorem 2 (FB representations encode all optimal policies) .

Let $(F,B,(\pi_{z}))$ be a forward-backward representation of a reward-free MDP
with respect to some measure $\rho$.

Then, for any bounded reward function $r\colon S\times A\to{\mathbb{R}}$, the following
holds. Set

$$z_{R}\mathrel{\mathop{:}}=\int_{s,a}r(s,a)B(s,a)\,\rho(\operatorname{d}\!{}s,\operatorname{d}\!{}a).$$

(3)

assuming the integral exists.
Then $\pi_{z_{R}}$ is an optimal policy for reward $r$ in the MDP.
Moreover, the optimal $Q$-function $Q^{\star}$ for reward $r$ is
$Q^{\star}(s,a)=F(s,a,z_{R})^{\!\top}\!z_{R}$.
```

> [!notation]
> - $\rho$ — the measure on state-action pairs with respect to which the forward-backward representation is defined.
> - $F$ — the forward map $F:\mathcal{S}\times\mathcal{A}\times\mathbb{R}^m\to\mathbb{R}^m$.
> - $\Upsilon$ — the backward map $\Upsilon:\mathcal{S}\times\mathcal{A}\to\mathbb{R}^m$.
> - $g_\zeta$ — the greedy policy associated with task weight $\zeta$.
> - $\zeta_r$ — the representation of reward $r$ obtained by integrating $r$ against $B$ with respect to $\rho$.

## Proof

The source proves that the action-value function obtained by applying the greedy policy $g_{\zeta_r}$ and the successor measure factorisation gives the Bellman optimal action at every state and action, so the greedy policy is optimal and $F(s,a,\zeta_r)^\top\zeta_r$ equals $Q^\star(s,a)$.

## Remarks

- The source writes the task representation as `z_R`, the forward map as `F`, the backward map as `B` and the policy family as `\pi_z`; this note writes $\zeta_r$, $F$, $\Upsilon$ and $g_\zeta$.
- The theorem assumes an exact forward-backward representation; the source bounds the loss from an approximate representation separately in [[Forward-backward successor-measure error bounds approximate optimality]].
