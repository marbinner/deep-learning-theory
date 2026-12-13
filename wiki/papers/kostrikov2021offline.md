---
type: paper
title: "Offline Reinforcement Learning with Implicit Q-Learning"
authors: ["Ilya Kostrikov", "Ashvin Nair", "Sergey Levine"]
year: 2021
venue: "International Conference on Learning Representations (ICLR 2022)"
arxiv: "2110.06169"
summary: "Introduces implicit Q-learning (IQL), an offline reinforcement learning algorithm that never evaluates action values at actions the dataset does not contain, by fitting the state value to an upper expectile of the dataset action values."
review: draft
---

## What it shows

> [!notation]
> - $\tau$ — the expectile level: the level of the upper expectile of the action values that the state value is fitted to, a hyperparameter between 0 and 1.
> - $Q$ — the action value: the expected discounted return from a state and an action.
> - $V$ — the state value: the expected discounted return from a state under the policy the values define.
> - $s$ — a state of the environment; $s'$ the state that follows it.
> - $a$ — an action taken in a state.
> - $r$ — the reward received for taking an action in a state.
> - $\gamma$ — the discount factor of the return.

- Implicit Q-learning (IQL), an offline reinforcement learning algorithm: the state value function is fitted to an upper expectile of the action values of the dataset actions at its state, with the asymmetric squared loss of expectile regression, the action values are fitted to the reward plus the discounted state value of the next state by the mean squared error, and no step of the training evaluates the action values at an action outside the dataset (Sections 4.1 to 4.3, Equations 5 and 6).
- The expectile level interpolates between the two: the value learning defines the whole spectrum of methods between SARSA ($\tau = 0.5$, the mean) and Q-learning ($\tau \to 1$, the maximum over the dataset actions), and a larger expectile approximates the maximum better while being harder to optimize (Section 4.4).
- Theorem 3: the state value of expectile level $\tau$ converges, as $\tau \to 1$, to the maximum action value over the actions of the support of the behavior policy of the optimal action value constrained to the dataset support; Corollary 2.1 bounds every state value of level $\tau$ by that maximum, and Lemma 2 says the state value grows with the level; the convergence of Theorem 3 rests on Lemma 1, which takes a random variable of bounded support (Section 4.4).
- The policy is extracted by advantage-weighted regression, after or concurrently with the value fitting, since the policy does not influence the value function: a likelihood-weighted regression on the dataset actions with weights the exponentiated advantage $Q(s,a) - V(s)$ over an inverse temperature, which never queries an action outside the dataset (Section 4.3, Equation 7); the two $Q$-functions of clipped double Q-learning take the minimum in both the value and the policy update.
- On the [[D4RL]] benchmark IQL matches the best prior method on the MuJoCo locomotion tasks (total 692.4 against 698.5 for CQL) and outperforms every prior method on the harder Ant Maze tasks (total 378.0 against 303.6 for CQL and 163.8 for [[TD3-BC]]), where multi-step dynamic programming is essential; on antmaze-umaze-diverse-v0 CQL scores higher (84.0 against 62.2) (Section 5.2, Table 1); it also attains the best total on the combined Kitchen and Adroit tasks (1348.3, Table 1).
- It runs faster than the baselines: less than 20 minutes for 1M updates on one GTX 1080 GPU (the Conclusion; Table 1 lists 20m), about 4 times less than the authors' JAX reimplementation of CQL (Section 5.2, Runtime).
- After an offline initialization, 1M steps of online interaction leave IQL with the best total on the Ant Maze tasks (473.7 against 231.1 for CQL and 108.3 for AWAC), though CQL finetunes to higher scores than IQL on the two umaze tasks (Section 5.3, Table 2).
- On the Ant Maze tasks a larger expectile is crucial: with larger $\tau$ the method approximates Q-learning better and scores higher (Section 5.2, Figure 3). On the toy u-shaped maze, IQL with $\tau = 0.95$ learns values that closely match the true optimal values, while one-step policy evaluation degrades to zero far from the rewarding state (Section 5.1, Figure 2).

## Limits

- The optimality results are about the ideal solutions of Equations 5 and 6 and the limit $\tau \to 1$: Lemma 1 takes a random variable of bounded support, and Theorem 3 and Corollary 2.1 are stated for the ideal solutions of Equations 5 and 6 under the paper's assumption of unlimited capacity and no sampling error, with no finite-sample bound and no result for neural-network function approximation given (Section 4.4).
- The policy extraction step applies an implicit constraint through advantage-weighted regression, as prior work on that objective says, although the value training applies neither a constraint nor a regularizer (Sections 1 and 2).
- The paper's D4RL comparison is in Section 5.2, in addition to the Section 5.1 toy u-shaped maze that is not part of D4RL; the authors note that the Adroit and Kitchen tasks are comparatively less discriminating, most reinforcement learning methods performing there similarly to imitation learning (Section 5.2).
- For the finetuning experiments the reproduced offline results of CQL were worse than the results its paper reports, so the finetuning table reports the authors' own CQL runs (Appendix C).
- The venue above is the record of the paper's publication at ICLR 2022, carried by the OpenAlex record (W3205794883, publication date 2022-04-25) and the Semantic Scholar record, both read through their public APIs; the OpenReview page it names sits behind a browser verification and could not be opened from this machine, and the arXiv page shows no journal reference.
