---
type: paper
title: "Safe and Efficient Off-Policy Reinforcement Learning"
authors: ["Rémi Munos", "Tom Stepleton", "Anna Harutyunyan", "Marc G. Bellemare"]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1606.02647"
summary: "Expresses importance sampling, Q(λ) with off-policy corrections and tree-backup as one return-based off-policy operator, derives Retrace(λ) from it, and proves its convergence in policy evaluation and in control."
review: draft
---

## What it shows

- Importance sampling, Q(λ) with off-policy corrections, tree-backup and the new Retrace(λ) are one operator, Equation (3), with four choices of the trace coefficients `c_s`; Retrace(λ) takes `c_s = λ min(1, π(a_s|x_s)/μ(a_s|x_s))` (Section 2, Equation (3), Table 1).
- Theorem 1: for a fixed target policy and behaviour policy, and trace coefficients between zero and the ratio of their probabilities of the action taken, which may depend on the whole history, the operator has the unique fixed point of the target value function and is a contraction with the discount factor as its modulus (Section 3.1, Theorem 1).
- Theorem 2: in control, with target policies that are increasingly greedy in the estimate and a pessimistic initialization, the distance to the optimal value shrinks by the discount factor each iteration, plus a term that vanishes as the policies become greedy in the limit (Section 3.2, Theorem 2).
- Theorem 3: the online Retrace(λ) algorithm, which updates each state-action pair along a sampled trajectory with accumulated traces, converges to the optimal value almost surely when the target policies are increasingly greedy and become greedy in the limit, under the Robbins–Munro conditions on the stepsizes, with all state-action pairs visited infinitely often, with trajectories of finite second moment, and with the transition operators of the target policy and of the truncated behaviour policy asymptotically commuting (Section 3.3, Theorem 3).
- As a corollary, Watkins' Q(λ) converges almost surely to the optimal value, which the paper states was an open problem since 1989 (Section 4.2).
- On 60 Atari 2600 games of the Arcade Learning Environment, in a DQN-style agent that replays sequences of 16 steps, Retrace(λ) is the best on 30 games and tree-backup on 15 of the remainder, with one tie between them on Freeway (Table 3 gives 16 for tree-backup, counting that tie), and both are above Q-learning and the Q*(λ) algorithm at λ=1 (Section 5, Appendix F, Tables 2 and 3).

## Limits

The convergence results are stated for a finite Markov decision process, with an extension of Theorems 1 and 2 to continuous or infinite action spaces, and the control results are for a sequence of target policies that becomes greedy in the limit. The online result of Theorem 3 assumes that the transition operators of the target policy and of the truncated behaviour policy asymptotically commute, which the paper calls a technical assumption and lists its removal among the open questions (Section 4.2). The experiments are on Atari 2600 games only, with a single architecture and with rewards clamped into the interval from minus one to one (Appendix F).
