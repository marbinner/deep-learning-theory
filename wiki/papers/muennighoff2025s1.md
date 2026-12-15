---
type: paper
title: "s1: Simple test-time scaling"
authors: [Niklas Muennighoff, Zitong Yang, Weijia Shi, Xiang Lisa Li, Li Fei-Fei, Hannaneh Hajishirzi, Luke Zettlemoyer, Percy Liang, Emmanuel Candès, Tatsunori Hashimoto]
year: 2025
venue: "Proceedings of the 2025 Conference on Empirical Methods in Natural Language Processing (EMNLP 2025)"
arxiv: "2501.19393"
doi: "10.18653/v1/2025.emnlp-main.1025"
summary: "Introduces budget forcing and s1K, trains s1-32B on Qwen2.5-32B-Instruct, and reports that sequential scaling improves AIME24 accuracy but flattens at six times and hits the context window."
aliases: ["Muennighoff et al. 2025", "s1"]
review: draft
---

## What it shows

- Distinguishes sequential test-time scaling, in which later computation depends on earlier computation, from parallel scaling, in which computations run independently, and calls budget forcing a simple sequential method that sets a maximum or minimum number of thinking tokens by appending the end-of-thinking delimiter early or suppressing it and appending “Wait” (Section 3.1).
- Trains s1-32B by supervised fine-tuning Qwen2.5-32B-Instruct on 1,000 questions with reasoning traces, and reports that with budget forcing it exceeds o1-preview on MATH and AIME24 by up to 27% and extrapolates AIME24 accuracy from 50% to 57% beyond the model's performance without the intervention (Abstract, Section 4.2).
- Reports that accuracy with budget forcing eventually flattens at six times (the rightmost point, where the model is prevented from stopping its thinking six times) and that suppressing the end-of-thinking delimiter too often produces repetitive loops; comparing s1-32B with budget forcing against the base model with majority voting, the paper finds the sequential model is not caught by parallel majority voting (Section 4.2).
- Reports that at a 512-step prompt, 12 of the 30 AIME24 questions produce responses that exceed the context window and lower accuracy, and that combining the sequentially scaled model with parallel majority voting or REBASE tree search offers a way to scale beyond a fixed context window (Section 6.2, Figure 7).

## Limits

The sequential-versus-parallel comparison in Figure 4 pairs the fine-tuned s1-32B model with budget forcing against the base Qwen2.5-32B-Instruct model with majority voting, so the two sides differ in fine-tuning as well as in the scaling method. The paper notes that REBASE adds a forward pass of a reward model at each step, and does not count that compute in its reported average thinking tokens (Figure 7 caption). The evaluation is on AIME24, a 30-question competition mathematics benchmark, with MATH also reported in the abstract.
