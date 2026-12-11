---
type: paper
title: "Advantage-Weighted Regression: Simple and Scalable Off-Policy Reinforcement Learning"
authors: ["Xue Bin Peng", "Aviral Kumar", "Grace Zhang", "Sergey Levine"]
year: 2019
venue: "arXiv preprint"
arxiv: "1910.00177"
summary: "Introduces advantage-weighted regression (AWR), an off-policy reinforcement learning algorithm that fits a value function and a policy by two supervised regressions, weighting replayed actions by the exponentiated advantage."
review: draft
---

## What it shows

- Advantage-weighted regression (AWR), a simple off-policy algorithm for model-free reinforcement learning whose iterations consist of two supervised regression steps: a value function is fitted to returns in a replay buffer, and the policy is fitted to the actions in the buffer, each state-action pair weighted by the exponentiated advantage, the advantage being the return of the action less the value fitted to the state (Section 3, Algorithm 1).
- A derivation of the update as an approximate solution of a constrained policy search problem: maximizing the expected improvement of a policy over the policy that collected the data, subject to a KL divergence constraint, whose Lagrangian gives a new policy proportional to the data-collecting policy times the exponentiated advantage, which is then projected onto the parameterized policies by weighted maximum likelihood (Section 3.1, Equations 3 to 10).
- An extension of the derivation to data collected by a mixture of past policies, which the replay buffer approximates — the paper says the replay strategy is analogous to modeling the sampling policy as a mixture — with a single value function fitted to the weighted average of the per-policy values (Section 3.2, Equations 11 to 16).
- Competitive performance with TRPO, PPO, DDPG, TD3, SAC and RWR on the OpenAI Gym discrete and continuous control benchmarks, on motion imitation tasks with a 34 DoF humanoid and an 82 DoF dog, and on fully off-policy learning from static datasets of demonstrations, where it can be read as advantage-weighted behavior cloning (Sections 5 and 5.4).

## Limits

- The paper shows no guarantee of the practical algorithm: the derivation optimizes an approximation of the expected improvement that matches it to first order, with the error bound referred to Schulman et al. (2015) rather than proved, and the implemented update fixes the Lagrange multiplier of the KL constraint to a constant and clips the weights in place of enforcing the constraint (Section 3.3).
- The paper compares with a custom implementation of RWR and with its own AWR implementation, and does not reproduce MPO, which it reports as unable to reach the published performance (Section 5.1, footnote).
- AWR lags SAC on the most complex task of the suite, Humanoid-v2, and is generally less sample-efficient than the current state-of-the-art off-policy algorithms (Section 5.1).
- The static-dataset experiments use datasets of one million timesteps collected from demo policies trained with SAC, and compare with BCQ and BEAR on those tasks only (Section 5.4).