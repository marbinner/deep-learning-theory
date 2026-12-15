---
type: result
summary: "In a discounted MDP with finite action space and an i.i.d. batch, MSQP learns a near-optimal policy under partial coverage of one comparator and realizability of the soft Q-function and its dual only."
rigor: proved
kind: theorem
provenance: published
source: "[[uehara2023offline]]"
locator: "Theorem 4"
assumes: ["[[Discounted Markov decision process]]", "[[Independent batch of transitions]]", "[[Partial coverage under one comparator policy]]", "[[Temperature condition for soft Q-learning]]", "[[Soft-Q realizability and dual]]", "[[Minimax soft-Q-learning with penalization]]"]
independent-of: [initialization, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

For an infinite-horizon [[Discounted Markov decision process]] with state space $\mathcal{S}$, finite action space $\mathcal{A}$ and bounded reward, with an i.i.d. batch $D$ of size $n$ ([[Independent batch of transitions]]), suppose the unregularized optimal policy $g^\star$ satisfies $\lVert g^\star/\beta\rVert_\infty\leq C_0<\infty$, the soft-optimal comparator $g_\alpha^\star$ satisfies [[Partial coverage under one comparator policy]], and the temperature $\alpha>0$ satisfies [[Temperature condition for soft Q-learning]] with $\alpha=c/n^{1/8}$. If the soft-optimal action-value function and its Lagrange multiplier lie in the bounded classes $\mathcal{Q}$ and $\mathcal{Z}$ ([[Soft-Q realizability and dual]]), then for every $\varepsilon>0$, [[Minimax soft-Q-learning with penalization]] with sample size at least

$$\varepsilon^{-8}\operatorname{Poly}\!\left(\lvert\mathcal{A}\rvert,U_{\mathcal{Q}},U_{\mathcal{Z}},C_{\mathcal{Q}},\log\frac{\lvert\mathcal{Q}\rvert\lvert\mathcal{Z}\rvert}{\delta},(1-\gamma)^{-1},\log C_0,R_{\max}\right)$$

returns a policy $\hat g_\alpha$ with $J(g^\star)-J(\hat g_\alpha)\leq\varepsilon$ with probability at least $1-\delta$.

```quote
#### Theorem 4 (PAC guarantee of $\hat{\pi}_{\alpha}$) .

Fix any $\epsilon>0$. Suppose Assumptions 1, 2, 3, and 4 hold for $\alpha=c/n^{1/8}$ and $\|\pi^{\star}_{0}/\pi_{b}\|_{\infty}\leq C_{0}$, $C_{\mathcal{Q},d_{\pi^{\star}_{\alpha},\mu_{0}}}<\infty$. Then, if $n$ is at least

$\displaystyle\epsilon^{-8}\mathrm{Poly}(|\mathcal{A}|,\mathcal{B}_{\mathcal{Q}},\mathcal{B}_{\mathcal{L}},C_{\mathcal{Q},d_{\pi^{\star}_{\alpha},\mu_{0}}},\ln(|\mathcal{Q}||\mathcal{L}|/\delta),(1-\gamma)^{-1},\ln(C_{0}),R_{\max}),$

with probability at least $1-\delta$, we can ensure $J(\pi^{\star})-J(\hat{\pi}_{\alpha})\leq\epsilon$.
```

> [!notation]
> - $g^\star$ — the unregularized optimal policy of the MDP.
> - $\beta$ — the behavior policy that collected the batch.
> - $J(g)$ — the expected discounted return of policy `g` from the initial state distribution.
> - $\mathcal{Q}$ — the class of candidate action-value functions.
> - $U_{\mathcal{Q}}$ — the bound on functions in `\mathcal{Q}`
> - $C_0$ — the bound on the per-step behavior ratio
> - $\alpha$ — the entropy-regularization temperature, chosen as `c/n^{1/8}` for a constant `c>0`.
> - $\mathcal{A}$ — the finite action space.
> - $\mathcal{Z}$ — the class of dual functions.
> - $\varepsilon$ — the suboptimality tolerance.
> - $\delta$ — the failure probability.
> - $c$ — a positive constant.
> - $\operatorname{Poly}$ — a polynomial with positive constant coefficients in the listed quantities.

## Proof

The source proves the $L^2$ convergence of the soft-Q estimator in Theorem 1 using the saddle-point characterization and realizability of $q_\alpha^\star$ and $l_\alpha^\star$ without Bellman completeness, then converts the $L^2$ error into a policy suboptimality bound through the Lipschitz continuity of the softmax (Section 5, using Theorem 3 and bounding $J(g^\star)-J(g_\alpha^\star)$ by choosing $\alpha$).

## Remarks

- The comparators in the guarantee are the soft-optimal policy $g_\alpha^\star$ and the original optimal policy $g^\star$; the source claims the bound requires only coverage of the single comparator, not [[Full concentratability]], and only realizability of the two functions, not [[Bellman completeness]].
- The rate is $O(\varepsilon^{-8})$ in sample complexity, slower than the $O(\varepsilon^{-6})$ of the density-ratio estimator of Zhan et al. (2022) cited by the source; the faster $O(\varepsilon^{-2})$ rate of the companion algorithm requires the additional soft margin of [[Minimax Q-learning learns under partial coverage and a soft margin]].
- The source notes that $\mu_0$ need not be covered by the batch distribution in density ratio, because the coverage condition is on the function-class-relative coefficient and the batch state marginal; an example is contextual bandits under external validity (Section 5).