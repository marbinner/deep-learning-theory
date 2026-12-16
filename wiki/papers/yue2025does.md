---
type: paper
title: "Does Reinforcement Learning Really Incentivize Reasoning Capacity in LLMs Beyond the Base Model?"
authors:
  - Yang Yue
  - Zhiqi Chen
  - Rui Lu
  - Andrew Zhao
  - Zhaokai Wang
  - Yang Yue
  - Shiji Song
  - Gao Huang
year: 2025
venue: "NeurIPS 2025 Oral; ICML 2025 AI4MATH workshop best paper"
arxiv: "2504.13837"
summary: "Compares base and RLVR-trained language models by pass@k on mathematics, code and visual reasoning, finding higher pass@1 but lower coverage at large k and reasoning paths already present in the base model."
review: draft
---

## What it shows

- Compares base models and RLVR-trained models by pass@$k$ curves on mathematics (GSM8K, MATH500, Minerva, Olympiad, AIME24 and AMC23), code (LiveCodeBench, HumanEval+ and MBPP+) and visual reasoning (MathVista-TestMini and MathVision-TestMini). At small $k$ the RLVR models are more likely to sample a correct response, but as $k$ grows the base models catch up and surpass them across benchmarks, indicating broader coverage of solvable problems (Sections 3.1–3.3, Figures 2–4).
- Reports that the problems solved by the RLVR model are also solvable by its base model, that RLVR models have narrower reasoning coverage than their base models, and that the reasoning paths used by the RLVR model are already present in the sampling distribution of the base model (Section 4.1, Figure 6 and summary).
- Finds the same picture for RLVR models trained with Oat-Zero and DAPO, and reports that the response perplexity under the base model of RL-trained responses falls in the lower portion of the base model's own response distribution (Section 3.1, Figure 11; Section 4.1, Figure 6).
- Reports that distillation from a stronger teacher model, unlike RLVR, expands the reasoning boundary beyond the base model (Section 4.2, Figure 7).
- Experiments use Qwen2.5 base variants at 7B, 14B and 32B and LLaMA-3.1-8B, with SimpleRLZoo, Oat-Zero, DAPO, CodeR1-Zero-Qwen2.5-7B and DeepCoder-14B; sampling uses temperature 0.6 and a top-p value of 0.95 with at most 16,384 generated tokens, except for the DeepCoder-14B comparison, where both models take a 32k response length (Section 3.1 and Sections 3.2–3.3).

## Limits

- The conclusions are drawn from released base and RLVR models on the benchmark sets listed above; the pass@$k$ comparison is over finite sample counts, and the paper's claim about reasoning capacity is bounded by what those evaluations measure.
- The paper manually checks the validity of chains of thought only on subsets of the most challenging problems (Section 3.1), not on every correct sample.
- The paper analyzes existing RLVR training runs and does not itself propose or prove a mechanism for how diversity is lost during training; it leaves root-cause analysis of the observed curves to its Section 4.1 measurements of perplexity and reasoning paths.
