---
type: paper
title: "Scalable trust-region method for deep reinforcement learning using Kronecker-factored approximation"
authors: ["Yuhuai Wu", "Elman Mansimov", "Shun Liao", "Roger Grosse", "Jimmy Ba"]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1708.05144"
summary: "Introduces ACKTR, which applies a Kronecker-factored trust-region natural-gradient update to both the actor and the critic of an advantage actor-critic agent and reports 2- to 3-fold better sample efficiency on average."
review: draft
---

## What it shows

- [[ACKTR]] applies Kronecker-factored approximate curvature to both the policy and the value function of an advantage actor-critic agent, and scales the update by a trust region that limits the change of the policy in KL divergence (Abstract, Section 3).
- On six Atari 2600 games, ACKTR is more sample efficient than A2C on all six over 10 million timesteps (Section 5.1, Figure 1), and after 50 million timesteps it reaches a higher mean reward than A2C on all six (Table 1). TRPO learns only Seaquest and Pong within 10 million timesteps (Section 5.1).
- On Atlantis, ACKTR reaches a reward of 2 million in 600 episodes and 2.5 million timesteps, where A2C needs 6000 episodes and 25 million timesteps for the same result (Section 5.1, Figure 2).
- On eight MuJoCo continuous-control tasks trained for 1 million timesteps, ACKTR outperforms the baselines on six and is competitive with A2C on Walker2d and Swimmer (Section 5.2, Figure 3). At 30 million timesteps it reaches the paper's reward threshold in fewer episodes than A2C and TRPO on every task except Swimmer (Table 2).
- ACKTR also learns three MuJoCo tasks directly from pixels and reaches a higher final reward than A2C after 40 million timesteps (Section 5.2, Figure 4).
- Its computation per timestep is at most 25% higher than A2C's (Section 5.4, Table 3).

## Limits

- The paper reports an algorithm and experiments, with no convergence or performance guarantee for the trust-region K-FAC update.
- The TRPO baseline on Atari uses a smaller architecture than ACKTR and A2C because of the cost of its conjugate-gradient inner loop, so the Atari comparison is not between equal networks (Section 5).
- Table 1 reports ACKTR and A2C after 50 million timesteps and TRPO after 10 million, averaged over two seeds; the results on the remaining Atari games are from one seed with no hyperparameter tuning (Table 1, Appendix B).
- Appendix E measures the exact KL change during training and finds it close to the trust-region radius; it does not bound the error of the Kronecker approximation.
