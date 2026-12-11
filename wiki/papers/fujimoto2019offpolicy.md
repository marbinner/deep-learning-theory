---
type: paper
title: "Off-Policy Deep Reinforcement Learning without Exploration"
authors: ["Scott Fujimoto", "David Meger", "Doina Precup"]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning (ICML 2019), PMLR 97:2052-2062"
arxiv: "1812.02900"
summary: "Introduces extrapolation error, the failure of off-policy value learning on a fixed batch, and batch-constrained Q-learning, whose deep version BCQ maximizes over actions a generative model proposes, each moved by a bounded perturbation."
review: draft
---

## What it shows

- Extrapolation error, an error of off-policy value learning that comes from the mismatch between the state-action pairs of a fixed dataset and those the current policy visits, and the argument that it is the reason standard off-policy deep reinforcement learning fails on a batch: DDPG learns a value function that diverges and performs worse than the behavioral agent that collected the same data, in a final-buffer, a concurrent and an imitation setting on Hopper-v1 (Section 3, Figure 1).
- A tabular account of the error: Q-learning sampled from a batch converges to the optimal value function of the Markov decision process the batch defines (Theorem 1), the tabular extrapolation error vanishes for every reward function exactly when the transition distributions agree where the policy visits (Lemma 1), and in a deterministic Markov decision process it vanishes for a policy exactly when the policy is batch-constrained, that is, when every state-action pair it visits is in the batch (Theorem 2).
- Batch-constrained Q-learning (BCQL), the tabular update that takes the maximum in the target over the actions the batch contains at the next state, which converges to the optimal value function under the conditions of Q-learning (Theorem 3) and, under the same conditions in a deterministic Markov decision process with a coherent batch, to the optimal batch-constrained policy, so that it matches or outperforms every batch-constrained policy from every state of the batch, and the source says it therefore outperforms the behavioral policy (Theorem 4).
- Batch-Constrained deep Q-learning (BCQ), the algorithm for continuous actions: a state-conditioned variational auto-encoder that generates candidate actions from the batch, a perturbation model that moves each candidate by at most a bound, a Q-network that selects the highest valued of the perturbed candidates, and two Q-networks whose weighted minimum and maximum form the value target (Section 4.2, Equations 11 to 13, Algorithm 1).
- On four batch tasks in MuJoCo environments, BCQ is the only method that matches or outperforms the behavioral policy in every task, and its value estimates stay stable where those of DDPG and DQN diverge; behavioral cloning is the best method on the imitation task (Section 5, Figures 2 and 3).
- An ablation of the bound on the perturbation finds that a larger bound lowers performance and destabilizes the value function on the imitation task (Appendix D.1, Figure 7), and an ensemble of value networks stabilizes the value function but does not constrain the action space to the actions of the batch as well as BCQ does (Appendix D.2, Figure 8).

## Limits

- The theorems are for tabular, finite Markov decision processes, and the deep algorithm has no guarantee: the convergence results of Theorems 3 and 4 are those of tabular Q-learning, and the paper gives no bound on the value error of BCQ.
- Theorem 2 needs a deterministic Markov decision process, and its existence claim also a coherent batch, in which every transition of the batch ends in a state of the batch unless that state is terminal; Theorem 4 needs a deterministic one and a coherent batch, and the paper notes that coherency holds trivially for data collected in trajectories.
- The authors report that with slight changes to the hyper-parameters BCQ failed periodically on the concurrent task in HalfCheetah-v1, with an unstable value function after 750,000 or more iterations on some seeds, and suggest that the generative model may then fail to output actions in the distribution of the batch (Appendix B.2).
- The experiments are on MuJoCo locomotion tasks with continuous actions, five seeds each; the paper presents no discrete-action experiment of BCQ, and its DQN baseline discretizes each action dimension into ten values (Section 5, Appendix F and G).
