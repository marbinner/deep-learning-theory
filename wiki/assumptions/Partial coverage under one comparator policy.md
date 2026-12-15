---
type: assumption
summary: "One comparator policy has finite density ratio to the batch distribution, and its squared error on the function class is controlled in expectation by the same error under the batch distribution."
axis: data
source: "[[uehara2023offline]]"
locator: "Definition 1, Assumption 1, and the remarks after Theorem 4"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

In a [[Discounted Markov decision process]] with batch distribution $P_b$ over $\mathcal{S}\times\mathcal{A}$ and initial distribution $\mu_0$, a comparator policy $g$ satisfies **partial coverage under one comparator policy** when:

1. the density-ratio coefficient $\lVert \chi_g/P_b\rVert_\infty$ is finite, where $\chi_g$ is the discounted occupancy of $g$ when the initial state is drawn from the state marginal of $P_b$;
2. the model-free concentrability coefficient
$$C_{\mathcal{Q}}=\sup_{Q\in\mathcal{Q}}\frac{\mathbb{E}_{s\sim \nu_{g,\mu_0}(s),\,a\sim\beta^\diamond(\cdot\mid s)}[\lvert Q(s,a)-Q^\star_g(s,a)\rvert^2]}{\mathbb{E}_{(s,a)\sim P_b}[\lvert Q(s,a)-Q^\star_g(s,a)\rvert^2]}$$
is finite, where $\beta^\diamond$ is the flattened behavior policy uniform on the actions supported by $\beta$, $Q^\star_g$ is the target action-value function of $g$, and $\mathcal{Q}$ is the function class.

```quote
#### Definition 1 (Model-free concentrability coefficient) .

Define

$\displaystyle C_{\mathcal{Q},d_{\pi^{\star}_{\alpha},\mu_{0}}}\coloneqq\sup_{q\in\mathcal{Q}}\frac{\mathbb{E}_{s\sim d_{\pi^{\star}_{\alpha},\mu_{0}},a\sim\pi^{\diamond}_{b}(a\mid s)}[\|q(s,a)-q^{\star}_{\alpha}(s,a)\|^{2}_{2}]}{\mathbb{E}_{(s,a)\sim P_{b}}[\|q(s,a)-q^{\star}_{\alpha}(s,a)\|^{2}_{2}]}$

where $\pi^{\diamond}_{b}(\cdot\mid s)=\begin{cases}0\quad&\pi_{b}(\cdot\mid s)=0\\ 1/|\{a\in\mathcal{A}\mid\pi_{b}(a\mid s)>0\}|\;&\pi_{b}(\cdot\mid s)>0\end{cases}$ is the flattened behavior policy.

Clearly, $C_{\mathcal{Q},d_{\pi^{\star}_{\alpha},\mu_{0}}}$ is smaller than density-ratio-based concentrability coefficient, in other words,

$$C_{\mathcal{Q},d_{\pi^{\star}_{\alpha},\mu_{0}}}\leq\max_{(s,a)}\frac{d_{\pi^{\star}_{\alpha},\mu_{0}}(s)\pi^{\diamond}_{b}(a\mid s)}{P_{b}(s)\pi_{b}(a\mid s)}.$$
```

> [!notation]
> - $g$ — a policy of the MDP.
> - $g^\star$ — the unregularized optimal policy of the MDP.
> - $\beta$ — the behavior policy that collected the batch.
> - $\mu_0$ — the initial state distribution.
> - $P_b$ — the batch distribution over `\mathcal{S}\times\mathcal{A}`.
> - $\nu_{g,\mu_0}$ — the discounted state-action occupancy of `g` starting from `\mu_0`
> - $\chi_g$ — the discounted state-action occupancy of `g` when the initial state is drawn from the state marginal of `P_b`.
> - $Q$ — a candidate action-value function in the class Q.
> - $\mathcal{Q}$ — the class of candidate action-value functions.
> - $C_0$ — the bound on the per-step behavior ratio in Theorems 4 and 5.
> - $C_{\mathcal{Q}}$ — the model-free concentrability coefficient of `g` for the class `\mathcal{Q}`.
> - $s$ — a state of the MDP.
> - $\alpha$ — the temperature of the entropy regularization in the soft-optimal comparator.

## Remarks

- The source writes the policy as `\pi`, the behavior policy as `\pi_b`, the flattened policy as `\pi^{\diamond}_{b}`, and the class as `\mathcal{Q}`; this note writes the policies as $g$ and $\beta$, because $\pi$ is the circle constant.
- The source's Theorem 4 requires the per-step ratio $\lVert g^\star/\beta\rVert_\infty\leq C_0$ for the unregularized optimal policy (written `\pi^\star_0` in the theorem), the finite model-free coefficient and finite density-ratio coefficient for the soft-optimal comparator, together with its Assumption 1 and the temperature condition (see [[Temperature condition for soft Q-learning]]); Theorem 5 requires the ratio $\lVert g^\star/\beta\rVert_\infty\leq C_0$ for the optimal comparator (Sections 5 and 6).
- The source states that $C_{\mathcal{Q}}$ is smaller than the density-ratio-based concentrability coefficient (Definition 1), and its PAC guarantees additionally assume the per-step behavior ratio bounded by $C_0$ (Theorems 4 and 5).