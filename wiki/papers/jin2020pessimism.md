---
type: paper
title: "Is Pessimism Provably Efficient for Offline RL?"
authors: ["Ying Jin", "Zhuoran Yang", "Zhaoran Wang"]
year: 2020
arxiv: "2012.15085"
summary: "Proposes pessimistic value iteration for offline episodic MDPs, bounds suboptimality by uncertainty along the optimal trajectory, and shows minimax feature-space coverage rates for linear MDPs."
review: draft
---

> [!notation]
> - $\Lambda_h$ — the regularized feature design matrix at step h.
> - $h$ — a step index of an episode.
> - $\beta_{\mathrm{unc}}$ — the scaling parameter of the uncertainty penalty.
> - $\psi$ — the known feature map of the linear MDP.
> - $s$ — a state of the MDP.
> - $a$ — an action available at a state.
> - $N$ — the number of trajectories.
> - $\zeta$ — the logarithmic confidence factor.
> - $r$ — the reward.
> - $T$ — the horizon of an episode.
> - $\varepsilon$ — the suboptimality tolerance.
> - $\xi$ — the confidence parameter.

## What it shows

- Sets up episodic offline reinforcement learning from a compliant dataset of trajectories and decomposes suboptimality into spurious correlation, intrinsic uncertainty and optimization error (Sections 2 and 3, Lemma 3.1).
- Introduces pessimistic value iteration (PEVI): it forms empirical Bellman backups by regularized least squares, subtracts an uncertainty penalty from the estimated action values, clips them to the valid value range, and acts greedily on the result (Section 4.2, Algorithm 2).
- For general MDPs, Theorem 4.2 bounds the suboptimality of a pessimistic policy by the sum along the optimal policy's trajectory of the uncertainty quantifier, removing the spurious-correlation term under a high-probability event (Section 4.1).
- Defines linear MDPs with a known state-action feature map of dimension $m$ and linear transition kernels and expected rewards, and constructs the uncertainty quantifier from the ridge-regression design matrix $\Lambda_h$ (Definition 4.3 and Equations 4.5 to 4.7).
- Theorem 4.4 proves that for a linear MDP, PEVI's suboptimality at any initial state $x$ is at most $2\beta_{\mathrm{unc}}\sum_h \mathbb{E}_{\pi^\star}[\sqrt{\psi(s_h,a_h)^\top \Lambda_h^{-1}\psi(s_h,a_h)}\mid s_1=x]$ with high probability, where the expectation is only along the optimal policy's trajectory and the data collection process is only required to be compliant with the MDP.
- Corollary 4.5 shows that if the design matrix dominates a constant multiple of the expected feature covariance along the optimal trajectory with high probability, PEVI's suboptimality is $O(m^{3/2}T^2N^{-1/2}\sqrt{\zeta})$; if that covariance has rank at most $r$, it is $O(mT^2N^{-1/2}\sqrt{\zeta})$.
- Theorem 4.7 proves a matching information-theoretic lower bound over linear MDPs and compliant datasets, showing that the feature-space uncertainty dependence of Theorem 4.4 is minimax optimal up to factors of dimension and horizon (Section 4.3).
- Extends the analysis to kernel function approximation with data splitting (Section 4.4).

## Limits

- The linear-MDP guarantee requires the feature map to be known and the transition kernel and expected reward to be linear in it; it is not a result for arbitrary nonlinear function approximation.
- The result requires a compliant data-collecting process, not i.i.d. state-action sampling, but does not require a fixed behavior policy or uniform coverage; the coverage condition is stated as an event on the feature covariance along the optimal trajectory.
- The suboptimality bound of Theorem 4.4 is data-dependent through $\Lambda_h$ and involves the expectation under the optimal policy's trajectory; Corollary 4.5 turns it into a sample-size rate only under its covariance-coverage event.
- The paper's algorithm uses the uncertainty bonus of online exploration with its sign reversed; it assumes bounded rewards and finite-horizon episodic MDPs, and the kernel extension uses data splitting that reduces the effective sample per iteration.