---
type: paper
title: "Direct Preference Optimization: Your Language Model is Secretly a Reward Model"
authors: ["Rafael Rafailov", "Archit Sharma", "Eric Mitchell", "Stefano Ermon", "Christopher D. Manning", "Chelsea Finn"]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023), DOI 10.52202/075280-2338"
arxiv: "2305.18290"
summary: "Introduces direct preference optimization: a language model is fitted to preference pairs by a classification loss on the log ratio of the policy's probability to the reference model's, with no reward model and no reinforcement learning."
review: draft
---

## What it shows

- Introduces [[Direct preference optimization]] (DPO), a parameterization of the reward model of RLHF in which the optimal policy of the KL-constrained reward maximization objective can be read off in closed form, so that the objective is optimized by a binary cross-entropy loss on the policy alone, with no reward model and no sampling from the language model during fine-tuning (Section 4, Eq. (7)).
- The reparameterization loses no reward: Theorem 1 shows that under mild assumptions every equivalence class of reward functions, two rewards being equivalent when they differ by a function of the prompt alone, can be written as a log ratio of a policy and a reference policy times the KL coefficient (Section 5.1). Proposition 1 of Appendix A.6 states the assumptions the source has in mind — the reference policy gives every answer positive probability and the coefficient is positive — and there that class contains one such reward, so the reparameterization loses nothing of the reward it starts from.
- The gradient of the loss raises the log probability of the preferred response and lowers that of the dispreferred one, each example weighted by how wrongly the implicit reward orders the pair; the source reports that a version of the method without this weight can degenerate the language model (Section 4).
- On the reward-KL frontier of a controlled sentiment task DPO reaches the highest expected reward for all KL values of the frontier, and its reward-KL tradeoff dominates that of PPO, including PPO with the ground-truth reward (Section 6.1, Figure 2). On the TL;DR summarization of Section 6.2 its GPT-4 win rate at temperature 0.0 is about 61%, against 57% for PPO at its own optimal sampling temperature, which is also 0.0.
- Fine-tuning with DPO matches or improves response quality over PPO-based RLHF in summarization and single-turn dialogue with language models up to 6B parameters, and it stays better than PPO on news articles of CNN/DailyMail when the policies are evaluated on an input distribution they were not trained on (Sections 6.2, 6.3 and Table 1). The arXiv version of the abstract says "matches or improves" where the published NeurIPS version says "improves"; the wording here is the arXiv version's, the one this note quotes.

## Limits

The theory covers the preference model of the loss, Bradley–Terry and Plackett–Luce, and what the reparameterization represents. The loss is derived under the Bradley–Terry model of preferences, and the source shows the same objective under the more general Plackett–Luce model (Section 4 and Appendix A.3). The experiments are on language models up to 6B parameters and on sentiment, summarization and one-step dialogue, with win rates judged by GPT-4 rather than by humans alone; generalization out of distribution is examined once, on CNN/DailyMail. The paper leaves open how reward over-optimization shows up in this setting, and asks whether the slight decrease in performance of its Figure 3 is an instance of it.

> [!notation]
> - $\beta$ — the KL coefficient of the RLHF objective that the loss comes from: the weight the Kullback–Leibler divergence of the policy from the reference model enters with, and the factor of the log ratio of the two policies in the implicit reward.
