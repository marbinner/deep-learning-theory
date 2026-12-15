---
type: paper
title: "Batch Value-function Approximation with Only Realizability"
authors: ["Tengyang Xie", "Nan Jiang"]
year: 2021
venue: "International Conference on Machine Learning (ICML 2021)"
arxiv: "2008.04990"
summary: "Gives Batch Value-Function Tournament (BVFT), a value-based algorithm with polynomial sample complexity under realizability and a strong pushforward concentrability condition."
review: draft
---

> [!notation]
> - $\mathcal{S}$ — the finite state space.
> - $\mathcal{A}$ — the finite action space.
> - $s$ — a state of the MDP.
> - $a$ — an action available at a state.
> - $\mu$ — the data distribution over state-action pairs.
> - $\mu_0$ — the initial state distribution, written `d_0` by the source.
> - $P$ — the transition kernel.
> - $C$ — the pushforward concentrability coefficient, the product of its factors $C_{\mathcal{A}}$ and $C_{\mathcal{S}}$.
> - $\gamma$ — the discount factor.
> - $\varepsilon$ — the suboptimality tolerance.
> - $\Delta$ — the realizability error of the value-function class, written $\Delta_{\mathcal{F}}$.
> - $\delta$ — the failure probability.
> - $V_{\max}$ — the upper bound on the value functions.

## What it shows

- Introduces Batch Value-Function Tournament (BVFT), which discretizes candidate functions, partitions state-action pairs by the discretized values of pairs of candidates, compares candidates by their projected Bellman residual, and outputs the survivor of the pairwise tournament.
- Under its Assumption 1, a pushforward concentrability condition requiring $\mu(a\mid s)\geq1/C_{\mathcal{A}}$, $P(s'\mid s,a)/\mu(s')\leq C_{\mathcal{S}}$ and $\mu_0(s)/\mu(s)\leq C_{\mathcal{S}}$ with $C=C_{\mathcal{S}}C_{\mathcal{A}}$, Theorem 2 gives a policy suboptimality bound $(4+8\sqrt{C})\Delta_{\mathcal{F}}/(1-\gamma)^2+\varepsilon V_{\max}$ with probability at least $1-\delta$ and sample size $\tilde O(C^2\log(\lvert\mathcal{F}\rvert/\delta)/(\varepsilon^4(1-\gamma)^8))$.
- The representation condition is only realizability of the value-function class, measured by the approximation error $\Delta_{\mathcal{F}}$; the guarantee degrades gracefully when realizability is not exact.
- Discusses model selection and off-policy evaluation applications, and proves that the stronger pushforward concentrability implies the standard concentrability of Chen and Jiang (2019).

## Limits

- The guarantee needs pushforward concentrability, which bounds $P(s'\mid s,a)/\mu(s')$ for every state-action pair and every next state, and is stronger than the full concentrability of Chen and Jiang (2019); the source constructs an example where BVFT can output a suboptimal policy under mere full concentrability with infinite data.
- The algorithm enumerates pairs in the finite function class and is computationally inefficient for large classes, though it is polynomial when the class has polynomial cardinality.
- The source says that its positive result assumes a stronger data assumption and that the hardness conjecture of Chen and Jiang (2019) remains unsolved; it does not analyze access to states only through value profiles.
