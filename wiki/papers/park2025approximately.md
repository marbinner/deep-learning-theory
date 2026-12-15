---
type: paper
title: "Approximate Equivariance in Reinforcement Learning"
authors: ["Jung Yeon Park", "Sujay Bhatt", "Sihan Zeng", "Lawson L. S. Wong", "Alec Koppel", "Sumitra Ganesh", "Robin Walters"]
year: 2025
venue: "International Conference on Artificial Intelligence and Statistics 2025 (AISTATS 2025)"
arxiv: "2411.04225"
summary: "Bounds the invariance defect of the optimal value function of an MDP whose reward and transitions are only approximately invariant, by the two symmetry defects over the discount, and learns policies with relaxed group convolutions."
review: draft
---

## What it shows

- Definition 4 and Theorem 1: an MDP is invariant to the group $G$ up to a reward defect $\varepsilon_{\mathrm{R}}$ and a transition defect $\varepsilon_{\mathrm{P}}$ when every transformation of the group moves the reward by at most $\varepsilon_{\mathrm{R}}$ and the transition kernel by at most $\varepsilon_{\mathrm{P}}$ in an integral probability metric. For bounded rewards and a discount factor below one, the optimal value function is invariant up to $\alpha = (\varepsilon_{\mathrm{R}} + \gamma\, \rho_{\mathscr{F}}(V^\star)\, \varepsilon_{\mathrm{P}}) / (1 - \gamma)$, where $\rho_{\mathscr{F}}(V^\star)$ is the Minkowski functional of that metric at the optimal value function: the Kantorovich norm of $V^\star$ for the Kantorovich metric, the reward range for total variation. The same $\alpha$ bounds the gap of the optimal action–value function between a state–action pair and its image under an element of the group.
- The bound is uninformative at $\gamma = 1$; the paper treats the finite-horizon case in Appendix B, where the same kind of bound holds for the time-dependent value function.
- Sections 3.3 and 4.2: the architecture replaces each group convolution of an exactly equivariant actor–critic by a relaxed group convolution, a linear combination of exactly equivariant kernels with weights that depend on the group element and transform under the regular representation; the paper builds approximately equivariant versions of DrQv2 and SAC this way, for the encoder, the policy and the critics.
- Section 5: on four continuous control domains of the DeepMind Control Suite modified to break their symmetry (Acrobot, Cartpole, Ball in Cup, Reacher), the approximately equivariant agent outperforms the exactly equivariant one in Acrobot, performs similarly in two domains and is slightly worse in Reacher, and outperforms all baselines, including a non-equivariant agent; on stock trading with real financial data the approximately equivariant agents outperform the exactly equivariant and non-equivariant methods, and the paper reports increased robustness to noise at test time as a byproduct.

> [!notation]
> - $G$ — the group of transformations of the state and action spaces of the MDP.
> - $\varepsilon_{\mathrm{R}}$ — the reward defect of the MDP: the largest change of the reward a transformation of the group produces.
> - $\varepsilon_{\mathrm{P}}$ — the transition defect: the largest change of the transition kernel a transformation of the group produces, in the integral probability metric $d_{\mathscr{F}}$.
> - $\mathscr{F}$ — the class of test functions of the integral probability metric $d_{\mathscr{F}}$ between two transition kernels.
> - $\gamma$ — the discount factor of the infinite-horizon return, below one.
> - $\alpha$ — the invariance defect of the optimal value function: the bound of Theorem 1 on the difference of $V^\star$ at a state and at its image under an element of the group, and the same bound on the difference of the optimal action–value function at a pair and at its image.
> - $\rho_{\mathscr{F}}$ — the Minkowski functional of the class $\mathscr{F}$: the smallest $\rho$ with $\rho^{-1} f \in \mathscr{F}$.
> - $V^\star$ — the optimal value function of the MDP, the largest expected discounted return from a state.
> - $Q^\star$ — the optimal action–value function of the MDP, the same from a state and an action.

## Limits

- The bound of Theorem 1 is on the optimal value function of the MDP, not on what a learner estimates from a finite number of episodes: the paper states no sample-complexity or generalization bound for its algorithms, and the experiments compare trained agents at a fixed number of environment steps.
- The defect $\alpha$ grows like $(1 - \gamma)^{-1}$, so the statement is vacuous in the undiscounted limit; the paper says so and turns to a finite horizon.
- The relaxation of the convolution is a design choice taken from earlier work on relaxed group convolutions; the paper does not bound how much the relaxed layer costs in parameters or in estimation error, and the comparison with the exactly equivariant agent is empirical.
- The experiments are on small continuous-control domains and on one stock-trading data set, with confidence intervals over rollouts rather than a bound of the theory tested.