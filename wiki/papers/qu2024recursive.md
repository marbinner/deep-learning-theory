---
type: paper
title: "Recursive Introspection: Teaching Language Model Agents How to Self-Improve"
authors: [Yuxiao Qu, Tianjun Zhang, Naman Garg, Aviral Kumar]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2407.18219"
doi: "10.52202/079017-1754"
summary: "Introduces RISE, an iterative fine-tuning procedure on on-policy multi-turn rollouts that trains a language model to improve its own responses over several sequential turns on math reasoning tasks."
review: draft
---

## What it shows

- Trains with RISE, an iterative procedure that converts a single-turn problem into a multi-turn Markov decision process, unrolls the current model to collect on-policy trajectories, relabels each state with an improved next response — best-of-N from the model itself, or from a more capable model — and fine-tunes on the rollouts with a reward-weighted, advantage-centred regression (Sections 4.1 and 4.2).
- On GSM8K, after two iterations RISE raises the five-turn majority-vote accuracy of Llama2-7B from 10.5% at the base model to 55.0% at five turns without an oracle at test time (37.3% at one turn after the boost phase); Mistral-7B reaches 59.2% at five turns after one iteration, a 23.9-point gain the paper measures over its 35.3% first-turn accuracy after the boost phase; on MATH the five-turn number of Llama2-7B rises from 1.9% to 10.4% across the two iterations (Table 1).
- Reports that the same data trained with single-turn supervised fine-tuning does not instill improvement over turns: its five-turn accuracy stays far below the RISE runs and, on MATH, at or below the first-turn accuracy (Table 1, Section 6.1).
- Reports that improvements on responses drawn on-policy beat improvements on expert data alone, which the paper reads as removing a train-test mismatch between the distributions of context tokens (Section 6.4, Figure 8), and that a weaker model's on-policy rollouts can train a stronger model, while the reverse fails (Appendix A).
- Reports that the five-turn performance of the trained model exceeds sampling five responses in parallel at the first turn and voting on them, by 4 to 8 points on GSM8K (Section 6.1.1), that the trained model solves problems that first-turn pass@B with much larger B does not (Section 4.1, Figure 6; Section 6.1.1), and that with an oracle answering each response it beats parallel pass@K sampling at the first turn (Section 6.5, Figure 8, Right).
- Reports that self-distillation, in which the improved responses are best-of-N samples of the learner itself, also lifts five-turn performance over the first turn on Mistral-7B and Llama-3-8B on GSM8K after one iteration (Table 2, Section 6.1.3).
- Reports that a model trained on MATH still improves its sequential performance on GSM8K, a model trained on GSM8K on MATH, and a model trained on the mixture of the two on SVAMP, which is used solely for evaluation (Table 3, Section 6.3).

## Limits

- The experiments train Llama2-7B and Mistral-7B on GSM8K and MATH, and Mistral-7B and Llama-3-8B on GSM8K in the self-distillation setting; Eurus-7B-SFT and GPT-3.5 are baselines the paper compares with, not models it trains. There are at most two training iterations and one iteration in the self-distillation setting, which the paper attributes to computational constraints (Sections 6 and 7).
- The main results use a more capable model to supply the improved responses; the fully self-generated variant is run once and does not outperform best-of-N at the first turn, which the paper says would take more iterations or fully online reinforcement learning (Section 6.1.3).
- The paper's account of why multi-turn conditioning helps — that the sequence of conditionals induces a more flexible marginal than one conditional on the prompt alone — it names a hypothesis and supports "with empirical evidence", measured as the training loss on the oracle answer (Section 5).
