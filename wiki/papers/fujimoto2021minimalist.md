---
type: paper
title: "A Minimalist Approach to Offline Reinforcement Learning"
authors: ["Scott Fujimoto", "Shixiang Shane Gu"]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.06860"
summary: "Introduces TD3+BC, an offline reinforcement learning algorithm that adds a behaviour cloning term to the policy update of TD3 and normalizes the dataset, matching the prior state-of-the-art methods with less than half the computation."
review: draft
---

## What it shows

> [!notation]
> - $\varpi$ — the weight of the action value in the policy update of TD3+BC, set as a normalization of a constant $\alpha$ by the mean absolute value of the action values. The source writes it `λ`.
> - $\alpha$ — the constant that sets the balance between value maximization and imitation in that update. The source writes it `α`.
> - $Q$ — the action value: the expected discounted return from a state and an action.

- **The algorithm.** TD3+BC changes the deterministic policy gradient update of TD3, which maximizes the action value of the policy's action under the dataset, into an update that maximizes a scalar-weighted action value minus a squared-error behaviour cloning term on the dataset actions, with a single hyperparameter $\alpha$ that sets the balance between the two terms, the weight of the action value being a normalization by its mean absolute value (Section 1, Equations 1 and 2; Section 5, Equations 3 to 5). The only other change is normalizing each feature of every state of the dataset to mean 0 and standard deviation 1 (Section 5, Equation 4).
- **The benchmark.** On the D4RL benchmark of continuous-control tasks, trained for 1 million time steps and averaged over 5 seeds, TD3+BC attains a total normalized score of 979.3 against 974.6 for Fisher-BRC, 764.3 for CQL and 595.3 for behaviour cloning, surpassing or matching the state-of-the-art offline algorithms in most tasks and never underperforming vanilla behaviour cloning, even on the expert tasks (Section 6, Table 2, Figure 5).
- **The cost.** Training TD3+BC for 1 million time steps takes 39 minutes, against 2 hours 8 minutes for Fisher-BRC and 4 hours 11 minutes for CQL: the changes add effectively no cost to the underlying TD3 algorithm (Section 6, Table 3).
- **The ablations.** Without behaviour cloning regularization the RL algorithm alone does not achieve a high performance, except on some random datasets, and removing the state normalization has the least significant impact but still provides some benefit across tasks; performance is robust to the weighting between 2 and 3 and begins to degrade on select tasks as the algorithm approaches more reinforcement learning ($\alpha=4$) or more imitation ($\alpha=1$) (Section 6, Figures 5 and 6).

## Limits

- The paper states no theorem: the algorithm is motivated by the extrapolation-error account of offline RL (Section 1) and evaluated empirically on D4RL (Section 6), with the single hyperparameter tuned on Hopper-medium-v0 and Hopper-expert-v0 only (Appendix B).
- The source reports that offline-trained policies, TD3+BC included, exhibit huge variances in performance during a single evaluation, while the online-trained policy converges to a robust low-variance policy (Section 4, Figures 2 and 3); it hypothesizes distributional shift and poor generalization across unobserved states as the cause, and leaves the problem unsolved, a critical problem for the community to study (Section 4).
- The venue above is the record of the paper in the NeurIPS 2021 proceedings, read at the proceedings site; the arXiv page carries no journal reference and comments the paper as a NeurIPS 2021 Spotlight.
