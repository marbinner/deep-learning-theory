---
type: paper
title: "DAPO: An Open-Source LLM Reinforcement Learning System at Scale"
authors: ["Qiying Yu", "Zheng Zhang", "Ruofei Zhu", "Yufeng Yuan", "Xiaochen Zuo", "Yu Yue", "Weinan Dai", "Tiantian Fan", "Gaohong Liu", "Lingjun Liu", "Xin Liu", "Haibin Lin", "Zhiqi Lin", "Bole Ma", "Guangming Sheng", "Yuxuan Tong", "Chi Zhang", "Mofan Zhang", "Wang Zhang", "Hang Zhu", "Jinhua Zhu", "Jiaze Chen", "Jiangjie Chen", "Chengyi Wang", "Hongli Yu", "Yuxuan Song", "Xiangpeng Wei", "Hao Zhou", "Jingjing Liu", "Wei-Ying Ma", "Ya-Qin Zhang", "Lin Yan", "Mu Qiao", "Yonghui Wu", "Mingxuan Wang"]
year: 2025
venue: "arXiv preprint"
arxiv: "2503.14476"
summary: "Proposes DAPO, an open-source large-scale reinforcement learning system for language models, with four techniques over GRPO, reaching 50 points on AIME 2024 with Qwen2.5-32B."
review: draft
---

> [!note]
> The arXiv metadata lists 35 authors; the paper's own Contributions section (its title page says "Full author list in Contributions") also names Juncai Liu and Ru Zhang among the infrastructure contributors, and this note follows the metadata list.

> [!notation]
> - $\varepsilon_{\text{low}}$, $\varepsilon_{\text{high}}$ — the lower and upper bounds of the clipping of the importance ratio, as the source writes them.

## What it shows

- The DAPO objective (Equation 8): a group-relative policy-gradient objective with a decoupled clipping range, low and high bounds on the importance ratio, a token-level (rather than sample-level) loss normalised by the total number of tokens of the group, a group-mean-and-std advantage estimate with no value function and no KL term, and the constraint that each batch keeps only prompts whose group of samples has accuracy strictly between 0 and 1 (Dynamic Sampling).
- Clip-Higher (Section 3.1): with the default clipping range the upper bound makes it hard to raise the probability of low-probability tokens, so the entropy of the policy collapses; decoupling the upper clip and raising it (0.28 against 0.2 lower) enhances the entropy of the policy and yields more diverse samples in its experiments (Section 3.1, Figure 2).
- Dynamic Sampling (Section 3.2): prompts whose whole group is correct (or wholly wrong) give a zero advantage and so zero gradient; the algorithm samples further until a batch is filled with prompts of intermediate accuracy, keeping a consistent number of effective prompts per batch.
- Token-Level Policy Gradient Loss (Section 3.3): GRPO averages the loss within each response and then across responses, giving long responses a smaller per-token weight; DAPO divides by the total token count of the group instead, so long samples influence the update more and undesirable patterns in them are penalised.
- Overlong Reward Shaping (Section 3.4): truncated samples are given a length-aware penalty (Soft Overlong Punishment, Equation 13) that reaches its full size $-1$ once the response exceeds the maximum length, and the loss of truncated samples is masked (Overlong Filtering), instead of a punitive reward for every truncated sample.
- With Qwen2.5-32B as the base model, the progressive techniques raise AIME 2024 avg@32 from 30 (naive GRPO) to 50 (full DAPO), against 47 for DeepSeek-R1-Zero-Qwen-32B, with 50% of the training steps (Table 1, Section 4.2).
- During training the policy begins to exhibit reflection and backtracking that was absent at the start (Section 4.4, Table 2).

## Limits

The experiments train on the curated DAPO-Math-17K dataset (17K prompts with integer answers) and evaluate on mathematics competition problems (AIME 2024, avg@32), with a rule-based verifiable reward and one base model (Qwen2.5-32B); the authors say the algorithm "can be readily transferred to other tasks" but report no other domain. Hyperparameters (AdamW at a constant learning rate $1\times 10^{-6}$, 512 prompts per batch, 16 samples per prompt, $\varepsilon_{\text{low}} = 0.2$, $\varepsilon_{\text{high}} = 0.28$, maximum generation length 20480 tokens) are stated for their runs only. A later study finds that DAPO's Dynamic Sampling component did not improve performance in its setting ([[lian2025comparative]]); this page does not weigh that in.
