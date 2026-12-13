---
type: paper
title: "DeepSeek-Prover-V2: Advancing Formal Mathematical Reasoning via Reinforcement Learning for Subgoal Decomposition"
authors: ["Z. Z. Ren", "Zhihong Shao", "Junxiao Song", "Huajian Xin", "Haocheng Wang", "Wanjia Zhao", "Liyue Zhang", "Zhe Fu", "Qihao Zhu", "Dejian Yang", "Z. F. Wu", "Zhibin Gou", "Shirong Ma", "Hongxuan Tang", "Yuxuan Liu", "Wenjun Gao", "Daya Guo", "Chong Ruan"]
year: 2025
venue: "arXiv preprint, arXiv:2504.21801"
arxiv: "2504.21801"
summary: "The technical report of DeepSeek-Prover-V2, a 671-billion-parameter Lean 4 prover trained by supervised fine-tuning on expert-iteration non-CoT data and cold-start subgoal-derived chain-of-thought data, then by reinforcement learning."
review: draft
---

## What it shows

- Presents DeepSeek-Prover-V2, an open-source Lean 4 theorem prover, in a 7B and a 671B size, whose cold-start training data comes from a recursive theorem-proving pipeline in which DeepSeek-V3 decomposes a theorem into subgoals and formalizes them, a 7B prover resolves the subgoals, and the composed proof is appended to DeepSeek-V3's chain of thought (Abstract, Sections 2.1 and 2.2).
- Trains the 671B model on top of DeepSeek-V3-Base-671B by supervised fine-tuning with a constant learning rate of 5e-6 in a context window of 16,384 tokens, then by reinforcement learning with Group Relative Policy Optimization (GRPO) and binary verified-correct rewards, with a consistency reward in the early steps that penalizes proofs which omit the decomposed lemmas (Sections 2.2 and 2.3).
- Reports that DeepSeek-Prover-V2-671B reaches a pass ratio of 88.9% on MiniF2F-test with a sample budget of 8192, 37.1% on ProofNet-test with 1024 samples, and solves 47 of the 658 Lean 4 problems of [[PutnamBench]] in its latest release, with a sample budget of 1024 (of these, 649 are compatible with Lean 4.9.0 and were evaluated; the first run solved 49, and two were excluded as misformulated statements) (Section 3.2, Table 4; Abstract).
- Introduces ProverBench, 325 formalized problems, of which 15 are from the AIME 2024 and 2025 competitions, and reports that the model solves 6 of the 15 (Section 3.5, Tables 7 and 9).
- Reports that DeepSeek-Prover-V2-7B's base, DeepSeek-Prover-V1.5-Base-7B, was extended from a context length of 4,096 to 32,768 tokens, and that the extended model was fine-tuned on rollout data from the reinforcement learning of the 671B model, followed by the same reinforcement learning stage (Section 2.3, Distillation).

## Limits

- The report is a technical report of released models: it gives training recipes and benchmark numbers and proves no theorem. Its results are its own evaluation runs, with the sample budgets stated in its tables.
- The architecture of the 671B model is not described: the report says only that it is fine-tuned from DeepSeek-V3-Base-671B. The model card says the model shares the architecture of DeepSeek-V3, so the architectural numbers in the entry are those of DeepSeek-V3's configuration.
- An earlier version's claim that the 7B model solved 13 PutnamBench problems that the 671B model did not is withdrawn: the report attributes it to a user-interface bug in Lean 4.9.0 in the `apply?` tactic (Section 3.2, Reward Hacking in Reinforcement Learning).
- The report fine-tunes DeepSeek-V3-Base-671B rather than pretraining from scratch, and gives the SFT learning rate (5e-6) and context window (16,384 tokens) and the reinforcement-learning setup (256 problems, 32 candidate proofs, 32,768 tokens, binary rewards), but no optimizer, batch size or precision for that training (Section 2.3).
