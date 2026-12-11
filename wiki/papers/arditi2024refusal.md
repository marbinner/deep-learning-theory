---
type: paper
title: "Refusal in Language Models Is Mediated by a Single Direction"
authors: [Andy Arditi, Oscar Obeso, Aaquib Syed, Daniel Paleka, Nina Panickssery, Wes Gurnee, Neel Nanda]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2406.11717"
summary: Finds a single difference-in-means direction in 13 open chat models such that ablating it prevents refusal and adding it induces refusal, and turns it into a rank-one weight edit.
review: draft
---

## What it shows

- Extracts a "refusal direction" as the difference between the mean residual stream activations on harmful and on harmless instructions, over all layers and post-instruction token positions, and selects one layer and position by validation.
- Across 13 open-source chat models from 1.8B to 72B parameters, ablating this direction at all layers and token positions ("directional ablation") reduces refusal rates and elicits unsafe completions on JailbreakBench harmful instructions, while adding the vector at the selected layer induces refusal on harmless Alpaca instructions.
- Shows that directional ablation is equivalent to a rank-one edit of every weight matrix that writes to the residual stream, and that the edited models keep their scores on MMLU, [[AI2 Reasoning Challenge|ARC]] and GSM8K within the confidence interval of the original, except for Qwen 7B and Yi 34B; TruthfulQA accuracy falls consistently.
- Reports a mechanistic account of one adversarial suffix in Qwen 1.8B Chat: the suffix suppresses the expression of the refusal direction and shifts the attention of the heads that write to it away from the harmful instruction.

## Limits

The evidence is for 13 open chat models; the authors say the findings may not generalize to untested models, especially larger or proprietary ones. The extraction of the direction relies on heuristics and is presented as an existence proof, not as the best way to find it. The semantic meaning of the direction is left open: it may represent refusal, harm or danger. The analysis of adversarial suffixes is one suffix in one model.
