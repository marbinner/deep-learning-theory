---
type: paper
title: "GLM-4.5-Air model card"
authors: [Z.ai]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/zai-org/GLM-4.5-Air
summary: The model card of the released GLM-4.5-Air weights, with the parameter counts of the two GLM-4.5 models, their two reasoning modes, the MIT licence of the weights and the address of the technical report.
review: draft
---

## What it shows

- Gives the size of the two models: GLM-4.5 has 355 billion total parameters with 32 billion active, and GLM-4.5-Air has 106 billion total parameters with 12 billion active.
- States that both models are hybrid reasoning models with a thinking mode for complex reasoning and tool use and a non-thinking mode for immediate responses.
- States that the base models, the hybrid reasoning models and their FP8 versions are open-sourced for both models under the MIT licence.
- Links the technical report of the series, [arXiv:2508.06471](https://arxiv.org/abs/2508.06471), the technical blog and the implementations in Transformers, vLLM and SGLang.

## Limits

- The card gives no architecture, no number of training tokens, no training data and no release date; the architecture and the training are in the technical report.
- It reports a single average score over 12 benchmarks for each model and no per-benchmark numbers.
