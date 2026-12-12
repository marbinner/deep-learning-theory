---
type: paper
title: "Maximum a Posteriori Policy Optimisation"
authors: ["Abbas Abdolmaleki", "Jost Tobias Springenberg", "Yuval Tassa", "Rémi Munos", "Nicolas Heess", "Martin Riedmiller"]
year: 2018
venue: "arXiv preprint"
arxiv: "1806.06920"
summary: "Introduces MPO, two off-policy reinforcement learning algorithms that alternate an E-step improving a variational distribution under a KL constraint with a supervised M-step, one of them non-parametric."
review: draft
---

## What it shows

- A derivation of policy improvement as coordinate ascent on a KL-regularized lower bound on the likelihood of optimality of a trajectory distribution (Equations 1–3), alternating an E-step that improves an auxiliary variational distribution with an M-step that updates the parametric policy in a supervised learning step (Section 3).
- An off-policy algorithm in which the E-step is a partial maximization with respect to the variational distribution: it sets that distribution to the current policy, estimates the unregularized action-value function from off-policy data, and maximizes a one-step KL-regularized objective, which the paper replaces with a hard KL constraint with parameter `epsilon`; with a non-parametric variational distribution the solution is the current policy times the exponential of the action value over a temperature found from a convex dual, and with a parametric one the step is optimized by likelihood-ratio or action-value gradients, as in TRPO or PPO but with the KL reversed (Section 3.2, Equations 6–9).
- An M-step that fits the policy by weighted maximum a-posteriori estimation of the re-weighted state-action samples of the E-step, with a Gaussian prior around the current policy whose covariance is the empirical Fisher information matrix divided by `lambda`, equivalently a KL penalty or a hard constraint on the forward KL divergence from the current policy to the new one (Section 3.3, Equations 10–12; Appendix D).
- Policy evaluation of the action-value function by the Retrace operator of [[munos2016safe]], fitted to off-policy data from an experience replay buffer by a squared loss with a target network copied after each M-step (Section 4, Equation 13).
- A monotonic-improvement guarantee for the KL-regularized policy optimization of the alternating updates when the prior on the parameters is uninformative (Appendix A).
- Experiments on 18 continuous control tasks of the DeepMind Control Suite and on the parkour domains, with a Gaussian policy, and a proof-of-concept on a subset of Atari games with a categorical policy, reporting that MPO is significantly more sample efficient than the on-policy PPO baseline and that the methods using Retrace hold a clear data-efficiency advantage over DDPG, with one set of hyperparameters across the tasks (Section 5, Appendices B and C).

## Limits

- The algorithm is derived for a discounted MDP with continuous states and actions; the discrete-control experiment is described by the authors as a proof of concept on which they do not obtain state-of-the-art performance (Appendix B).
- The use of Retrace for policy evaluation is an empirical finding: the paper notes that Retrace may not be guaranteed to be stable with function approximation (Section 4).
- The monotonic-improvement guarantee is for a variant of the algorithm with an uninformative prior on the parameters (Appendix A); the practical algorithm keeps a Gaussian prior around the current policy (Section 3.3), and the paper states no guarantee for that variant.
- The comparisons are experiments on simulated control tasks with the hyperparameters of Appendix C, not theorems; the only convergence statement in the paper is the monotonic improvement of Appendix A, for the variant with an uninformative prior.