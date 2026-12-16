---
type: paper
title: "Function Vectors in Large Language Models"
authors: [Eric Todd, Millicent L. Li, Arnab Sen Sharma, Aaron Mueller, Byron C. Wallace, David Bau]
year: 2024
venue: "International Conference on Learning Representations (ICLR)"
arxiv: "2310.15213"
summary: Extracts function vectors from attention heads in GPT-J, GPT-NeoX and Llama 2, which trigger an in-context task in zero-shot and shuffled-label prompts.
review: draft
---

## What it shows

- Extracts a **function vector** for a task as the sum of the task-conditioned mean outputs of a small set of attention heads, selected by average indirect effect across in-context learning tasks, and tests it by adding it to a hidden state at a chosen layer.
- On GPT-J 6B, GPT-NeoX 20B and Llama 2 70B, adding the function vector at about a third of the layers raises average accuracy over six tasks on shuffled-label and zero-shot prompts, from 5.5% to 57.5% on GPT-J zero-shot and from 8.2% to 83.8% on Llama 2 70B zero-shot (Table 2).
- The effect carries across 20 prompt templates and natural-text prompts, is strongest in early-middle layers and falls to near zero at late layers (Section 3.1, Appendix F, Figures 4, 14, 16 and 26).
- A vector optimized to match the top 100 or all 50k tokens of the function vector's decoded distribution performs worse than the function vector when added to the model (Table 6).
- Algebraic combinations of function vectors trigger some composed list tasks better than the extracted vector or ten-shot in-context learning, while other tasks resist composition (Section 3.3, Table 7, Appendix K).
- In GPT-J, three of the ten heads with highest average indirect effect are induction heads by prefix-matching score, and other high-effect heads are not (Appendix H).

## Limits

The study is empirical: it extracts vectors and measures top-1 accuracy on its curated tasks and models, and does not prove that a single vector is the mechanism of in-context learning in general. The tasks are relatively simple and mostly judged by whether the target is the first token of the answer; the models are GPT-J, GPT-NeoX and Llama 2, and the paper does not report how they were initialized, giving only their sizes and training-token counts and citing earlier papers for their pretraining. The composition result works on some list tasks and fails on others, and the paper offers only a hypothesis about which component of a task resists composition. The paper's evidence that function vectors differ from semantic embedding offsets combines experiments with an argument about cyclic tasks and a comparison to vocabulary projections.
