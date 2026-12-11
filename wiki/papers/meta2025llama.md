---
type: paper
title: "The Llama 4 herd: The beginning of a new era of natively multimodal AI innovation"
authors: [Meta]
year: 2025
venue: "Meta AI"
url: "https://ai.meta.com/blog/llama-4-multimodal-intelligence/"
summary: Meta's announcement of the Llama 4 family, which describes the mixture-of-experts architecture of Llama 4 Maverick and Scout, their native multimodality, their pretraining and their post-training pipeline.
aliases: ["The Llama 4 herd"]
review: draft
---

## What it shows

- Llama 4 Maverick has 17 billion active parameters and 400 billion parameters in all, and its layers alternate between a dense block and a mixture-of-experts block; each mixture-of-experts block has 128 routed experts and one shared expert, and each token is sent to the shared expert and to one of the 128 routed experts (Section "Pre-training").
- The models are natively multimodal, with early fusion of text and vision tokens into one backbone; the vision encoder is based on MetaCLIP and was trained separately in conjunction with a frozen Llama model (Section "Pre-training").
- Llama 4 pretraining uses FP8 precision, a hyperparameter recipe called MetaP that sets per-layer learning rates and initialization scales, and 200 languages (Section "Pre-training").
- The architecture interleaves attention layers that carry rotary position embeddings with layers that carry no positional embedding, and scales the attention temperature at inference time; the report calls this iRoPE (Section "Pre-training").
- Llama 4 Maverick was codistilled from Llama 4 Behemoth as a teacher model, with a distillation loss that weights soft and hard targets (Section "Pushing Llama to new sizes: The 2T Behemoth").
- Post-training runs lightweight supervised fine-tuning, then online reinforcement learning, then lightweight direct preference optimization (Section "Post-training our new models").

## Limits

- The report is an announcement and gives no learning rate, schedule, batch size, optimizer or weight decay for pretraining, and no parameter count beyond the rounded 17 billion active and 400 billion total.
- The section on iRoPE introduces it in the paragraph on Llama 4 Scout, and the report does not repeat the description for Llama 4 Maverick; the released configuration of Maverick carries the same interleaving of rotary and non-rotary layers.
- The report gives no evaluation protocol and no ablation of the architecture; the benchmark table is in the model card.
