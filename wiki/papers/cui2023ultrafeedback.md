---
type: paper
title: "UltraFeedback: Boosting Language Models with Scaled AI Feedback"
authors: [Ganqu Cui, Lifan Yuan, Ning Ding, Guanming Yao, Bingxiang He, Wei Zhu, Yuan Ni, Guotong Xie, Ruobing Xie, Yankai Lin, Zhiyuan Liu, Maosong Sun]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024), PMLR 235:9722-9744"
arxiv: "2310.01377"
summary: "Introduces UltraFeedback, a preference dataset in which GPT-4 rated four model responses to each of 63,967 instructions on four aspects and wrote a critique, and aligns open-source models on it."
review: draft
---

## What it shows

- Builds UltraFeedback by collecting 63,967 instructions from six public datasets (TruthfulQA, FalseQA, Evol-Instruct, UltraChat, ShareGPT, FLAN), sampling four responses per instruction from a pool of 17 models, and having GPT-4 give each response scalar scores on four aspects — instruction-following, truthfulness, honesty, helpfulness — with rationales, plus a textual critique, over 1 million feedback items in total (Section 2).
- Reports the dataset statistics: 255,864 conversations, an average of 185.1 prompt tokens and 305.3 response tokens, 340,025 comparison pairs and 255,864 critiques, the largest of the preference and critique datasets it compares (Table 1, Section 2.5).
- Trains UltraRM, a LLaMA2-13B reward model on UltraFeedback mixed with open-source preference datasets, and reports it outperforms the open-source reward models on four human-preference benchmarks (Section 3.1, Table 2); a version trained on UltraFeedback alone still beats the baselines on average.
- Aligns UltraLM-13B with best-of-$n$ sampling and with PPO on the UltraFeedback prompts, and reports the PPO version reaches the highest average win rate against text-davinci-003 and gpt-3.5-turbo among the compared models on AlpacaEval, Evol-Instruct and UltraChat (Sections 3.2-3.3, Table 3).
- Finds GPT-4's judgement agrees with three human annotators on 59.7% of 400 sampled pairs, rising to 68.6% with the majority vote of the annotators (Section 4.1, Table 4).

## Limits

- The paper assumes that powerful LLMs such as GPT-4 can imitate human annotators and act as fair evaluators, and states that LLMs still cannot model human preference precisely in all situations (Appendix A).
- UltraFeedback holds single-turn dialogues only, for time and budget reasons (Appendix A).
- GPT-4 makes mistakes and provides inaccurate feedback on some samples (the dataset card; the paper's Impact Statement also notes the biases of AI feedback).
- Decontamination against evaluation sets was done only against AlpacaEval, Evol-Instruct and UltraChat, and the paper asks users to decontaminate UltraFeedback against their own evaluation datasets (Appendix B).
