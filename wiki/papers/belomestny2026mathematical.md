---
type: paper
title: "Mathematical methods of reinforcement learning"
authors: ["Denis Belomestny", "Alexander Gasnikov", "Egor Gladin", "Alexey Naumov", "Artemy Rubtsov", "Yuri Sapronov", "Daniil Tiapkin", "Nikita Yudin"]
year: 2026
arxiv: "2607.06935"
summary: "A survey of reinforcement learning through operator theory: Markov decision processes, the Bellman operators as gamma-contractions, value and policy iteration, stochastic approximation, function approximation and constrained MDPs."
review: draft
---

> [!notation]
> - $\mathcal{M}$ — the Markov decision process tuple.
> - $\mathcal{S}$ — the set of states.
> - $\mathcal{A}$ — the set of actions.
> - $P$ — the Markov transition kernel.
> - $r$ — the reward function.
> - $V$ — a state-value function.
> - $Q$ — a state-action value function.
> - $\gamma$ — the discount factor.

## What it shows

- Sets up the Markov decision process as the tuple $\mathcal{M}=(\mathcal{S},\mathcal{A},P,r)$ with the interaction at time $t$: observe state, take action, receive reward, transition to the next state, with the goal of maximizing the cumulative reward (Section 2, "Main setup").
- Gives the three criteria for comparing policies — finite-horizon cumulative reward, discounted infinite-horizon return, and average reward — with the value and action-value functions of each (Section 2, Equations (2.1)–(2.6)).
- States that enlarging the policy class beyond stationary policies does not improve performance, because there always exists an optimal stationary policy (Section 2, citing Puterman 1994, Theorem 6.2.10).
- Derives the Bellman consistency equations for $V^\pi$ and $Q^\pi$, writes them in matrix form, and shows that $I-\gamma P^\pi$ is invertible, so each has a unique solution (Section 3.1.1, Equations (3.3)–(3.9)).
- States that the Bellman operators $\mathcal{B}_\pi$ and $\mathcal{B}^\pi$ are $\gamma$-contractions in the $\ell_\infty$-norm, with the proof for $\mathcal{B}_\pi$, and concludes by Banach's fixed-point theorem that the iterations $V_{k+1}=\mathcal{B}_\pi V_k$ and $Q_{k+1}=\mathcal{B}^\pi Q_k$ converge to $V^\pi$ and $Q^\pi$ (Section 3.1.1).
- Characterizes the optimal value function: the optimality operators are $\gamma$-contractions (citing Puterman, Proposition 6.2.4), the Bellman optimality equations have a unique solution, and a deterministic stationary policy is optimal if and only if its value function satisfies the optimality equation (Section 3.1.2, Proposition 1; the Q-function version is Proposition 2).
- States Value Iteration and Q-value iteration, and bounds the error of the iterates: $\lVert V_k-V^\star\lVert _\infty\leq\gamma^k/(1-\gamma)$ when the initialization lies in the range of the value functions (Proposition 3, Section 3.2).
- Surveys the rest of reinforcement learning through the same operator lens: stochastic approximation and temporal differences, function approximation in the linear and nonlinear settings, off-policy evaluation and learning, and constrained MDPs (Sections 4–7).

## Limits

- It is a survey: the results it states about contraction and fixed points are cited to Puterman (1994), not proved there, except where the survey gives its own short proof (the contraction of $\mathcal{B}_\pi$, the invertibility of $I-\gamma P^\pi$).
- The dynamic-programming chapters assume finite state and action spaces and deterministic rewards in $[0,1]$ (Section 3); the infinite-state-space case is treated in Chapter 7.
- The paper is from 2026 and is not yet published in a venue; the arXiv record gives no journal reference.