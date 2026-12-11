---
type: paper
title: "Steering Llama 2 via Contrastive Activation Addition"
authors: [Nina Panickssery, Nick Gabrieli, Julian Schulz, Meg Tong, Evan Hubinger, Alexander Matt Turner]
year: 2024
venue: "Proceedings of the 62nd Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), 2024"
arxiv: "2312.06681"
summary: Introduces Contrastive Activation Addition, which averages the difference of residual stream activations over contrast pairs into a steering vector, and steers seven behaviours of Llama 2 Chat with little loss on MMLU.
review: draft
---

## What it shows

- Defines Contrastive Activation Addition (CAA): a steering vector is the mean over a dataset of contrast pairs of the difference between the residual stream activations at the answer-letter token of the positive and the negative completion, at one layer.
- During inference the vector is added at every token position after the user's prompt, with a positive or negative multiplier.
- On Llama 2 7B Chat and 13B Chat, adding and subtracting the vectors raised and lowered the prevalence of seven behaviours (AI coordination, corrigibility, hallucination, myopic reward, survival instinct, sycophancy and refusal) on multiple-choice questions, and on open-ended generations as rated by GPT-4. The most effective layer was 13 in the 7B model and 14 or 15 in the 13B model.
- CAA changed behaviour beyond what system prompts achieved, and beyond supervised finetuning for three of the seven behaviours.
- MMLU accuracy, sampled at ten questions from each of 57 subjects, was not significantly changed by the intervention.

## Limits

The experiments are on Llama 2 7B and 13B Chat; the base model is used only to test transfer of vectors. The behaviours are measured by held-out multiple-choice questions (50 per behaviour) and by GPT-4 ratings of open-ended answers, not by human evaluation. Larger multipliers degraded the quality of open-ended text, so the multiplier range was limited. The paper reports that it did not optimize the finetuning and prompting baselines, so the comparisons are not upper bounds on those methods.
