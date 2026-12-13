---
type: paper
title: "Understanding R1-Zero-Like Training: A Critical Perspective"
authors: [Zichen Liu, Changyu Chen, Wenjun Li, Penghui Qi, Tianyu Pang, Chao Du, Wee Sun Lee, Min Lin]
year: 2025
venue: "COLM 2025"
arxiv: "2503.20783"
doi: 10.48550/arXiv.2503.20783
summary: "Identifies a response-level length bias and a question-level difficulty bias in the objective of GRPO, removes both in Dr. GRPO, and studies which base-model properties make R1-Zero-like RL training succeed."
review: draft
---

## What it shows

- GRPO's objective divides each response's token terms by its length and standardizes the centered outcome reward by the standard deviation of the group's rewards; the paper identifies the first as a response-level length bias, which favors brevity among correct responses and length among incorrect ones, and the second as a question-level difficulty bias, which gives questions whose group rewards have a low standard deviation (too easy or too hard) a larger weight in the update (Section 3.1, Equations (3) and the two bullets after it).
- Removing both normalizations recovers the PPO objective with the advantage estimated by a Monte Carlo return with the group mean as its baseline (Appendix A, Equations (6) and the PPO objective after it); the paper calls the result Dr. GRPO, and shows that its advantage is the REINFORCE leave-one-out advantage up to a factor that the number of sampled outputs per question sets and that the learning rate absorbs (Appendix A, "Unbiasedness").
- With the KL term removed (its coefficient set to zero), Dr. GRPO trained on the Qwen2.5-1.5B base model with a verifier reward on MATH prevents the response length from growing wildly during training, where GRPO keeps generating longer responses as its reward improvement slows, and reduces the length of incorrect responses on the evaluation benchmarks, which the paper reads as an unbiased optimizer mitigating overthinking (Section 3.2, Figure 5).
- Many open-source PPO implementations for LLM post-training normalize the loss by response length, which misaligns with the PPO objective and introduces the same length bias, although this was present before GRPO (Section 3.1, "Length Bias Also Exists in Open-Source PPO Implementations", Table 2).
- Among the base models, the Qwen2.5-Math models of the paper answer questions best with no prompt template, which the paper hypothesizes comes from pretraining on concatenated question-answer text; DeepSeek-V3-Base already produces self-reflection keywords before RL, and in DeepSeek-R1-Zero self-reflections are not positively correlated with higher accuracy (Sections 2.1 to 2.3).
- A minimalist recipe that RL-tunes Qwen2.5-Math-7B with Dr. GRPO on MATH level 3-5 questions with the Qwen-Math template reaches 43.3% on AIME 2024, reported as state-of-the-art for a 7B base model at the time (Section 1, Figure 2), and domain-specific pretraining raises the ceiling that RL can reach on a weak base model such as [[Llama 3.2 3B]] (Section 3.4, Figure 7).

## Limits

- The claim that GRPO's normalizations bias the optimization is the paper's reading of the objective (Section 3.1, Figure 4); the evidence that Dr. GRPO fixes the length growth is its own experiments on the Qwen2.5-Math and Llama-3.2 base models with a verifier reward, at one group size and a small set of hyperparameters (Sections 3.2, 3.4, Appendix G).
- The recovery of the PPO objective is stated for the setting of the paper: outcome reward, the group mean as baseline, and the KL term removed, whose coefficient the paper sets to zero throughout with a rule-based verifier (Section 3).
- The paper is about R1-Zero-like training of reasoning models with verifiable rewards; it does not measure the effect of Dr. GRPO with a learned reward model or on non-reasoning tasks.
