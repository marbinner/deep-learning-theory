---
type: result
summary: "If the forward-backward product approximates the successor density within an average error ε for every state-action pair, the greedy policy's value gap is at most 3ε times the reward norm over 1−γ."
rigor: proved
kind: theorem
provenance: published
source: "[[touati2021learning]]"
locator: "Appendix B, Theorem 8, part 1"
assumes: ["[[Discounted Markov decision process]]", "[[All stationary policies]]"]
independent-of: [data, initialization, objective, algorithm, regime]
about: ["[[Generalization across reward functions]]"]
review: draft
---

Let $F:\mathcal{S}\times\mathcal{A}\times\mathbb{R}^m\to\mathbb{R}^m$ and $\Upsilon:\mathcal{S}\times\mathcal{A}\to\mathbb{R}^m$ be arbitrary functions and let $g_\zeta(s)\in\arg\max_a F(s,a,\zeta)^\top\zeta$ for every $\zeta$. Let $\rho$ be a positive probability distribution on state-action pairs, let $M^g$ be the successor measure of policy $g$, and let $m^g$ be its density with respect to $\rho$. Define the estimated density $\hat m^\zeta(s,a,s',a')=F(s,a,\zeta)^\top \Upsilon(s',a')$. For any bounded reward $r$ with optimal value function $V^\star$, let $\zeta_r=\mathbb{E}_{(s,a)\sim\rho}[r(s,a)\Upsilon(s,a)]$. If for every $(s,a)$ the average absolute error over $(s',a')\sim\rho$ satisfies

$$\mathbb{E}_{(s',a')\sim\rho}\left\lvert\hat m^{\zeta_r}(s,a,s',a')-m^{g_{\zeta_r}}(s,a,s',a')\right\rvert\leq\varepsilon,$$

then the value function $\hat V^{g_{\zeta_r}}$ of the policy $g_{\zeta_r}$ for reward $r$ satisfies

$$\left\lVert\hat V^{g_{\zeta_r}}-V^\star\right\rVert_\infty\leq\frac{3\varepsilon\lVert r\rVert_\infty}{1-\gamma}.$$

```quote
#### Theorem 8 (If $F$ and $B$ approximate successor states, then the
policies $\pi_{z}$ yield approximately optimal returns) .

Let $F\colon S\times A\times Z\to Z$ and $B\colon S\times A\to Z$
be any functions, and define the policy $\pi_{z}(s)=\argmax_{a}F(s,a,z)^{\!\top}\!z$ for each $z\in Z$.

Let $\rho$ be any positive probability distribution on $S\times A$, and for each
policy $\pi$, let $m^{\pi}$ be the density of the successor state measure
$M^{\pi}$ of $\pi$ with respect to $\rho$. Let

$$\hat{m}^{z}(s,a,s^{\prime},a^{\prime})\mathrel{\mathop{:}}=F(s,a,z)^{\!\top}\!B(s^{\prime},a^{\prime}),\qquad\hat{M}^{z}(s,a,\operatorname{d}\!{}s^{\prime},\operatorname{d}\!{}a^{\prime})\mathrel{\mathop{:}}=\hat{m}^{z}(s,a,s^{\prime},a^{\prime})\rho(\operatorname{d}\!{}s^{\prime},\operatorname{d}\!{}a^{\prime})$$

(26)

be the estimates of $m$ and $M$ obtained via the model $F$ and $B$.

Let $r\colon S\times A\to{\mathbb{R}}$ be any bounded reward function. Let $V^{\star}$
be the optimal value function for this reward $r$. Let $\hat{V}^{\pi_{z}}$
be the value function of policy $\pi_{z}$ for this reward. Let
$z_{R}=\E_{(s,a)\sim\rho}[r(s,a)B(s,a)]$.

Then:

- 1.

If $\E_{(s^{\prime},a^{\prime})\sim\rho}\left\lvert\hat{m}^{z_{R}}(s,a,s^{\prime},a^{\prime})-m^{\pi_{z_{R}}}(s,a,s^{\prime},a^{\prime})\right\rvert\leq\varepsilon$ for any $(s,a)$ in $S\times A$, then
$\left\lVert\hat{V}^{\pi_{z_{R}}}-V^{\star}\right\rVert_{\infty}\leq 3\varepsilon\left\lVert r\right\rVert_{\infty}/(1-\gamma)$.
```

> [!notation]
> - $\varepsilon$ — the average absolute successor-density error bound.
> - $F$ — the forward map from state-action-weight triples to $\mathbb{R}^m$.
> - $\Upsilon$ — the backward map from state-action pairs to $\mathbb{R}^m$.
> - $\rho$ — the positive probability distribution on state-action pairs.
> - $g_\zeta$ — the greedy policy associated with task weight $\zeta$.
> - $\zeta_r$ — the representation of reward $r$ obtained from the backward map.
> - $M^g$ — the successor measure of policy $g$.
> - $\hat m^\zeta$ — the estimated successor density from $F$ and $\Upsilon$.
> - $\hat V^{g_\zeta}$ — the value function of policy $g_\zeta$ for reward $r$.
> - $Q^\star$ — the optimal action-value function for reward $r$.

## Proof

The source decomposes the suboptimality into the error in the estimated action values and the error in the greedy policy, then integrates the successor-density error against the reward and sums the geometric series to obtain the factor $1/(1-\gamma)$ and the constant 3.

## Remarks

- The bound concerns any bounded reward and requires no exact forward-backward representation; it controls the approximation through the density $m^{g_{\zeta_r}}$.
- The source gives two alternative error conditions in parts 2 and 3 of Theorem 8, one in the weak topology for Lipschitz rewards and one in dual norms.
