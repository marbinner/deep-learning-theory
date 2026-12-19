---
type: paper
title: "Does Reinforcement Learning Really Incentivize Reasoning Capacity in LLMs Beyond the Base Model?"
authors:
  - "Yang Yue"
  - "Zhiqi Chen"
  - "Rui Lu"
  - "Andrew Zhao"
  - "Zhaokai Wang"
  - "Yang Yue"
  - "Shiji Song"
  - "Gao Huang"
year: 2025
venue: "NeurIPS 2025"
arxiv: "2504.13837"
summary: "Tests by repeated sampling whether reinforcement learning with verifiable rewards expands a language model's reasoning coverage beyond its base model, and reports that it narrows coverage while improving pass@1."
review: draft
---

## What it shows

- Compares base models with RLVR-trained models on mathematics, code generation and visual reasoning by pass@$k$ up to $k=1024$: RLVR models do better at small $k$, but base models catch up and surpass them at large $k$ (Section 3, Figures 2 to 4).
- Reports that the sets of problems the RLVR model solves are nearly subsets of those the base model solves, and that perplexity of RLVR responses under the base model is lower than that of base responses, which the paper reads as the reasoning paths already being present in the base model's distribution (Sections 4.1 and C.7, Table 2).
- Compares several RLVR algorithms (PPO, GRPO, Reinforce++, RLOO, ReMax, DAPO) and finds similar pass@1 and pass@256 on its evaluation set, with the sampling efficiency gap still large (Section 4.3, Figure 8).
- Finds that distillation from a stronger teacher expands the pass@$k$ curve beyond the base model, unlike the RLVR models compared (Section 4.2, Figure 7).
- Reports that increasing the number of rollouts per prompt improves pass@$k$ slightly but still leaves the RL model behind its base model at large $k$, that matching the RL model's output entropy to the base model's does not remove the large-$k$ gap, and that training longer lowers pass@256 as pass@1 rises (Sections 4.4 and 4.5, Figures 1, 16 and 18).

## Limits

The paper says that many capable models and training pipelines are proprietary, that RL for language models is evolving rapidly, and that its conclusions are bounded by those practical constraints (Section 7). Its bases are evaluated with zero-shot prompts shared with the RLVR counterparts (Section 3); in mathematics, verification uses the final answer, and the paper checks a subset of chains of thought by hand to reduce lucky guesses (Sections 2.2 and 3.1). Its evaluation notes that pass@$k$ can include guessing as $k$ grows, and that at an astronomically large $k$ uniform sampling would find a correct path (Section 2.2). It leaves open whether scaling RLVR training or compute can surpass the base model (Sections 4.4 and 4.6).
