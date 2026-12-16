---
type: paper
title: "Offline Reinforcement Learning: Fundamental Barriers for Value Function Approximation"
authors: ["Dylan J. Foster", "Akshay Krishnamurthy", "David Simchi-Levi", "Yunzong Xu"]
year: 2022
venue: "Conference on Learning Theory (COLT 2022)"
arxiv: "2111.10919"
summary: "Proves information-theoretic lower bounds showing that offline RL with value-function approximation needs more than realizability and concentrability, resolving a conjecture of Chen and Jiang."
review: draft
---

> [!notation]
> - $\mathcal{S}$ — the finite state space.
> - $\mathcal{A}$ — the finite action space.
> - $\gamma$ — the discount factor.
> - $C$ — the concentrability coefficient of the data distribution.
> - $c$ — a positive absolute constant.
> - $Z$ — a terminal state not covered by the data distribution.
> - $\varepsilon$ — the suboptimality tolerance.
> - $K_{\max}$ — an upper bound on the number of states, written `S` in the source.

## What it shows

- Theorem 1.1 gives, for every bound $K_{\max}\geq9$ and every discount factor $\gamma\in(1/2,1)$, a family of MDPs with at most $K_{\max}$ states and two actions, a value-function class of size two satisfying all-policy realizability, and a data distribution with concentrability coefficient at most 16, such that any algorithm using fewer than $cK_{\max}^{1/3}$ samples is far from optimal on some instance of the family.
- The construction uses a planted-subset structure and strong over-coverage: the data distribution covers both planted states, which are reachable from the initial state under one action, and unplanted states, which no policy reaches, while the state $Z$ is not covered.
- Theorem 1.2 gives a lower bound when the data distribution is a mixture of admissible distributions: for every $K_{\max}\geq9$, every $\gamma\in(1/2,1)$ and every $C\geq64$, any algorithm using fewer than $c\min\{K_{\max}^{1/3}/(\log K_{\max})^2,2^{C/32},2^{1/(1-\gamma)}\}$ samples is far from optimal on some instance of a family with concentrability at most $C$. This uses a weak over-coverage phenomenon instead.
- The source notes extensions to policy evaluation, to learning an $\varepsilon(1-\gamma)^{-1}$-suboptimal policy with a lower bound of order $K_{\max}^{1/3}/\varepsilon$, to linear function approximation in dimension two, and to finite-horizon MDPs with horizon three.

## Limits

- The lower bound grows polynomially with the number of states rather than with the horizon or the number of actions, and it holds for finite state and action spaces; the paper does not analyze continuous state spaces or neural network function classes.
- The construction satisfies all-policy realizability, which is stronger than the value-function realizability assumed in the conjecture of Chen and Jiang (2019), and it does not satisfy Bellman completeness or the stronger pushforward concentrability condition used by Xie and Jiang (2021).
- The data distribution of Theorem 1.1 places mass on states unreachable from the initial state; Theorem 1.2 removes this strong over-coverage but obtains a quantitatively weaker bound that is either polynomial in the state-space size or exponential in the concentrability coefficient or the horizon.
