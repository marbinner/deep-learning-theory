---
type: paper
title: "DeepSeekMath: Pushing the Limits of Mathematical Reasoning in Open Language Models"
authors: [Zhihong Shao, Peiyi Wang, Qihao Zhu, Runxin Xu, Junxiao Song, Xiao Bi, Haowei Zhang, Mingchuan Zhang, Y. K. Li, Y. Wu, Daya Guo]
year: 2024
venue: "arXiv preprint"
arxiv: "2402.03300"
summary: "Continues pre-training a 7B code model on a 120B-token mathematical corpus and introduces Group Relative Policy Optimization, a policy gradient that uses the mean reward of a group of sampled outputs as its baseline."
review: draft
---

## What it shows

- The DeepSeekMath Corpus, 120B tokens of mathematical web pages filtered from Common Crawl, is several times larger than the mathematical corpora it is compared with, and a 1.3B model trained on it scores higher on eight English and Chinese mathematical benchmarks than the same model trained on MathPile, OpenWebMath or Proof-Pile-2 (Sections 2.1 and 2.2, Table 1).
- [[DeepSeekMath 7B|DeepSeekMath-Base 7B]], initialized from DeepSeek-Coder-Base-v1.5 7B and trained for 500B tokens, reaches 64.2% on GSM8K and 36.2% on MATH with chain-of-thought prompting, and 54.9% on MMLU and 59.5% on BBH (Sections 2.3, Tables 2 and 4).
- Group Relative Policy Optimization (GRPO) replaces the learned value function of PPO with the average reward of a group of outputs sampled for the same question, and adds the KL divergence from the reference policy to the loss instead of to the reward (Section 4.1, Equations (3) and (4)).
- Reinforcement learning with GRPO on chain-of-thought data of GSM8K and MATH raises DeepSeekMath-Instruct 7B from 82.9% to 88.2% on GSM8K and from 46.8% to 51.7% on MATH, and improves the out-of-domain benchmarks it reports (Section 4.2, Table 5).
- All of the methods the paper compares — supervised fine-tuning, rejection sampling fine-tuning, online rejection sampling fine-tuning, direct preference optimization, PPO and GRPO — are written as one expected gradient whose data source, reward and gradient coefficient differ; the gradient coefficient of GRPO is the group-relative advantage plus a KL term (Section 5.2.1, Table 10, Appendix A.1).

## Limits

- The evidence for GRPO is a set of comparisons on mathematical reasoning benchmarks of models of one family, at 1.3B and 7B parameters, with reward models trained by the authors.
- The paper observes that RL raises Maj@K but not Pass@K on GSM8K and MATH, and reads this as the output distribution becoming more robust rather than the model gaining capability (Section 5.2.2, Figure 7); it does not establish that the improvement transfers beyond the benchmarks it measures.
- The comparison of mathematical corpora is run on a 1.3B model, while the reported scores are of the 7B model trained on a mixture that includes the corpus.
