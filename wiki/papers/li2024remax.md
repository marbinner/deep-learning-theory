---
type: paper
title: "ReMax: A Simple, Effective, and Efficient Reinforcement Learning Method for Aligning Large Language Models"
authors: ["Ziniu Li", "Tian Xu", "Yushun Zhang", "Zhihang Lin", "Yang Yu", "Ruoyu Sun", "Zhi-Quan Luo"]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning, PMLR 235:29128-29163"
arxiv: "2310.10505"
summary: "Introduces ReMax, a REINFORCE policy-gradient method for the RL stage of RLHF whose baseline is the reward of that prompt's greedily sampled response, matching PPO with less memory, time and tuning."
review: draft
---

## What it shows

- In the RL stage of RLHF, three properties of the task differ from general reinforcement-learning tasks: fast simulation (the return is one query of the language and reward models), deterministic transitions (the next state appends the generated token, Eq. 4) and trajectory-level rewards (the reward is nonzero only at the end of the response, Eq. 3); PPO does not exploit them (Section 1.1, Section 3.3).
- [[ReMax]] builds on REINFORCE with a baseline: the gradient estimator averages, over the prompts of a batch and the tokens of each sampled response, the score function times the reward of the sampled response less a baseline that depends on the prompt alone (Eq. 8), and the baseline is the reward of the greedily sampled response of the prompt, each greedy token being the argmax of the policy's next-token distribution (Eq. 9). The estimator is unbiased, like PPO's, and trains no value model (Section 4.2, Proposition 1).
- The baseline serves as a normalization that compares the rewards of a random response with those of the greedy response: it reduces the variance of the gradient estimate and balances the reward magnitudes across prompts, adapting to both the prompt and the training process (Section 4.2).
- The variance of the estimator is bounded by a universal constant times the squared largest reward in absolute value, the squared response length and the squared upper bound of the norm of the score function, divided by the number of prompts (Proposition 1), and with learning rates of order $1/\sqrt{k}$ the algorithm converges to a stationary point in expectation (Proposition 2, informal; formal version Proposition 4).
- In a 2-armed bandit with a softmax policy, the variance is no larger than REINFORCE's without a baseline when the probability the policy gives the optimal action is at most one half plus one half of the optimal reward over the difference of the two rewards (in particular at most one half), and may be larger in the worst case, which stays bounded (Proposition 3).
- Fine-tuning Llama-2-7B on the full-hh-rlhf dataset, ReMax reaches an evaluation reward comparable with PPO's and a stable gradient norm, and a larger win rate over the same SFT initialization than PPO or DPO; DPO followed by ReMax reaches the highest win rate of 84.7% (Section 5.1, Figures 5 to 7).
- On 4 A800-80GB GPUs, fine-tuning a Llama-2-7B, ReMax trains without optimizer-state offloading, which PPO cannot do, and allows a batch size 1.4 times PPO's with offloading (152 against 112) at a training time per epoch about 1.6 times shorter (Table 2); the paper reports about 46% less GPU memory than PPO when training a 7B model (Abstract).
- Fine-tuning Mistral-7B-Instruct-v0.2 on 20k prompts of the sharegpt-en dataset against the UltraRM-13B reward model reaches a 94.78% win rate against text-davinci-003 on AlpacaEval and 7.739 on MT-Bench, which the paper reports as a new state of the art for open-source 7B models; with 40k prompts performance deteriorates, an over-optimization the paper attributes to the missing regularization (Section 5.3, Tables 3 and 4).

## Limits

- The unbiasedness (Proposition 1) and convergence (Proposition 2) results concern the stated objective of reward maximization; the convergence result is to a stationary point of a non-convex objective, not to a global optimum.
- The variance-reduction analysis (Proposition 3) is proved only for a 2-armed bandit with a softmax policy, which the paper says recasts token generation; the general case is left to future work (Section 4.3).
- The comparison with PPO in the experiments is not a matched one: the paper states that PPO might achieve similar results on the leaderboard models but would require more hyper-parameter tuning and computational resources than it had available (Section 5.3).
- The efficiency numbers (memory, batch size, wall-clock) are measurements on Llama-2-7B on A800-80GB GPUs, not general claims (Section 5.2, Table 2).
