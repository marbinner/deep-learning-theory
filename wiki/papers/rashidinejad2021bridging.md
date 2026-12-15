---
type: paper
title: "Bridging Offline Reinforcement Learning and Imitation Learning: A Tale of Pessimism"
authors: ["Paria Rashidinejad", "Banghua Zhu", "Cong Ma", "Jiantao Jiao", "Stuart Russell"]
year: 2021
venue: "Advances in Neural Information Processing Systems (NeurIPS 2021) and IEEE Transactions on Information Theory"
arxiv: "2103.12021"
summary: "Introduces single-policy concentrability, studies lower-confidence-bound offline learning in bandits and tabular MDPs, and characterizes the sample complexity as a function of the coverage of the optimal policy."
review: draft
---

> [!notation]
> - $C$ — the single-policy concentrability coefficient.
> - $g$ — a policy of the MDP.
> - $\mathcal{S}$ — the finite state space.
> - $\gamma$ — the discount factor.
> - $\varepsilon$ — the suboptimality tolerance.

## What it shows

- Defines the single-policy concentrability coefficient $C^g$ as the smallest constant bounding the ratio of the discounted occupancy of a policy to the batch state-action distribution, and takes $C^{\star}$ for an optimal policy; this restricts coverage to the state-action pairs that the optimal policy visits rather than to all policies (Section 2.3, Definition 1).
- Proposes offline value iteration with a lower-confidence-bound penalty (VI-LCB): it splits the data across iterations, subtracts a confidence penalty from each empirical Bellman backup, and keeps only monotone improvements of the value function (Section 5.1, Algorithm 3).
- Theorem 6 gives an expected suboptimality bound for VI-LCB in finite discounted MDPs under single-policy coverage $C^{\star}$: $O(\sqrt{\lvert\mathcal{S}\rvert\,C^{\star}/((1-\gamma)^5 n)})$, and a faster $O(\lvert\mathcal{S}\rvert/((1-\gamma)^4 n))$ bound when $C^{\star}$ is within $1+O(\log(n)/n)$ of one, recovering the imitation-learning rate for near-expert data (Section 5.2).
- Theorem 7 gives an information-theoretic lower bound over MDPs with single-policy concentrability at most $C^{\star}$: the worst-case expected suboptimality is at least the minimum of $1/(1-\gamma)$ and a term of order $\lvert\mathcal{S}\rvert/((1-\gamma)^2 n)+\sqrt{\lvert\mathcal{S}\rvert(C^{\star}-1)/((1-\gamma)^3 n)}$, showing that the coverage parameter controls the tabular minimax rate (Section 5.3).
- Studies the same lower-confidence-bound principle in offline multi-armed bandits and contextual bandits: in contextual bandits LCB is adaptively minimax optimal across the data-composition range, while in multi-armed bandits it is adaptively optimal for $C^\star\in[2,\infty)$ but provably not adaptive for all $C^\star$ (Sections 3 and 4).
- In tabular MDPs, identifies a gap between the upper and lower bounds in the intermediate regime where $C^{\star}=1+\Omega(1/n)$ and $O(1)$: the upper bound depends on $C^{\star}$ while the lower bound depends on $C^{\star}-1$; the paper conjectures that VI-LCB is optimal throughout and gives an episodic example supporting it (Section 5.4).

## Limits

- The theory is for tabular finite-state, finite-action discounted MDPs with i.i.d. state-action samples; the paper makes no claim for linear or general function approximation and lists that extension as future work (Section 7).
- The theorem assumes a finite single-policy concentrability coefficient for a deterministic stationary optimal policy; it does not cover function approximation or model misspecification.
- The lower bound and upper bound do not match in their dependence on $C^{\star}$ in the intermediate regime, and the paper says the horizon dependence of its upper bound is loose by a factor of $1/(1-\gamma)^2$ (Sections 5.2 to 5.4).