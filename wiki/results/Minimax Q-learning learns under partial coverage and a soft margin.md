---
type: result
summary: "In a discounted MDP with finite action space and an i.i.d. batch, MQP learns a near-optimal policy under partial coverage, realizability of Q and its dual, and a soft margin on optimal action-value gaps."
rigor: proved
kind: theorem
provenance: published
source: "[[uehara2023offline]]"
locator: "Theorem 5"
assumes: ["[[Discounted Markov decision process]]", "[[Independent batch of transitions]]", "[[Partial coverage under one comparator policy]]", "[[Q-function realizability and dual]]", "[[Soft margin on optimal action values]]", "[[Minimax Q-learning with penalization]]"]
independent-of: [initialization, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

For an infinite-horizon [[Discounted Markov decision process]] with state space $\mathcal{S}$, finite action space $\mathcal{A}$ and bounded reward, with an i.i.d. batch $D$ of size $n$ ([[Independent batch of transitions]]), suppose the optimal policy $g^\star$ satisfies $\lVert g^\star/\beta\rVert_\infty\leq C_0<\infty$ and [[Partial coverage under one comparator policy]], the optimal action-value function $q^\star$ and its Lagrange multiplier lie in the bounded classes $\mathcal{Q}$ and $\mathcal{Z}$ ([[Q-function realizability and dual]]), and $q^\star$ has a [[Soft margin on optimal action values|soft margin]] with constants $t_0$ and $\kappa\in(0,\infty]$. Then for every $\varepsilon>0$, [[Minimax Q-learning with penalization]] with sample size at least

$$\left(\frac{\lvert\mathcal{A}\rvert}{\varepsilon}\right)^{(4+2\kappa)/\kappa}\operatorname{Poly}\!\left(t_0^{-1},\lvert\mathcal{A}\rvert,U_{\mathcal{Q}},U_{\mathcal{Z}},C_{\mathcal{Q}},\log\frac{\lvert\mathcal{Q}\rvert\lvert\mathcal{Z}\rvert}{\delta},(1-\gamma)^{-1},\log C_0,R_{\max}\right)$$

returns a policy $\hat g_0$ with $J(g^\star)-J(\hat g_0)\leq\varepsilon$ with probability at least $1-\delta$.

```quote
#### Theorem 5 (PAC guarantee of $\hat{\pi}_{0}$) .

Suppose Assumptions 5, 6, and 7 hold and $\|\pi^{\star}/\pi_{b}\|_{\infty}\leq C_{0}$.
Fix any $\epsilon>0$. Then, if $n$ is at least

$\displaystyle\textstyle\{\frac{|\mathcal{A}|}{\epsilon}\}^{\frac{4+2\beta}{\beta}}\mathrm{Poly}\left(t^{-1}_{0},|\mathcal{A}|,\mathcal{B}_{\mathcal{Q}},\mathcal{B}_{\mathcal{L}},C_{\mathcal{Q},d_{\pi^{\star},\mu_{0}}},\ln\left(\frac{|\mathcal{Q}||\mathcal{L}|}{\delta}\right),(1-\gamma)^{-1},\ln(C_{0}),R_{\max}\right)$

with probability at least $1-\delta$, we can ensure $J(\pi^{\star})-J(\hat{\pi}_{0})\leq\epsilon$.
```

> [!notation]
> - $g^\star$ — the optimal policy of the MDP.
> - $\beta$ — the behavior policy that collected the batch.
> - $J(g)$ — the expected discounted return of policy `g` from the initial state distribution.
> - $q^\star$ — the optimal action-value function
> - $U_{\mathcal{Q}},U_{\mathcal{Z}}$ — bounds on functions in the two classes.
> - $C_0$ — the bound on the per-step behavior ratio
> - $t_0$ — the scale of the soft margin
> - $\mathcal{A}$ — the finite action space.
> - $\mathcal{Z}$ — the class of dual functions.
> - $\varepsilon$ — the suboptimality tolerance.
> - $\delta$ — the failure probability.
> - $\operatorname{Poly}$ — a polynomial with positive constant coefficients in the listed quantities.

## Proof

The source proves the $L^2$ convergence of the ordinary Q-estimator in Theorem 2 without Bellman completeness, uses the soft margin to turn the $L^2$ error into a bound on the probability of choosing a suboptimal action (Section 6), and restricts the greedy step to actions supported by the behavior policy. In the hard-margin case $\kappa=\infty$ the sample exponent becomes $O(\varepsilon^{-2})$ (Section 6).

## Remarks

- The source writes the soft-margin exponent as `\beta`; this note writes it $\kappa$ because $\beta$ is the behavior policy here. When there is a hard gap, $\kappa=\infty$ and the sample complexity is $O(\varepsilon^{-2})$ (Section 6); the source notes that the algorithm itself is agnostic to $\kappa$ and works for any value of it.
- [[Minimax soft-Q-learning learns under partial coverage with only realizability]] avoids the margin assumption but pays with $O(\varepsilon^{-8})$ sample complexity; the ordinary Q-learning guarantee still needs the partial coverage [[Partial coverage under one comparator policy]] and the bounded behavior ratio.
- The policy returned by MQP is greedy only over actions in the support of the behavior policy at each state, so it does not compare actions never observed anywhere; the guarantee concerns actions supported by the batch.