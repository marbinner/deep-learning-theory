---
type: paper
title: "NVIDIA-Nemotron-3-Ultra-550B-A55B-BF16 model card"
authors:
  - "NVIDIA"
year: 2026
venue: "Hugging Face"
url: "https://huggingface.co/nvidia/NVIDIA-Nemotron-3-Ultra-550B-A55B-BF16"
summary: "The model card of NVIDIA-Nemotron-3-Ultra-550B-A55B-BF16: its release date, licence, context length, reasoning modes and benchmark scores."
review: draft
---

## What it shows

- The model is NVIDIA-Nemotron-3-Ultra-550B-A55B-BF16, a frontier-scale text language model with 550 billion parameters in all and 55 billion active, released on 4 June 2026 under the OpenMDW License Agreement, version 1.1 (Model Summary, Release Date, License).
- Its architecture is a LatentMoE Mamba-2, mixture-of-experts and attention hybrid with multi-token prediction, a context length of up to 1M tokens and a reasoning mode that the chat template switches on and off (Model Summary, Model Architecture).
- It was pretrained on about 20 trillion tokens with an NVFP4 recipe in which most linear layers use NVFP4 and select layers, including latent projections, MTP layers, QKV and attention projections and embeddings, stay in BF16 or MXFP8; post-training was supervised fine-tuning, asynchronous GRPO reinforcement learning across many environments, multi-domain on-policy distillation and RLHF (Model Design, Training Methodology).
- The card reports benchmark scores on agentic, reasoning, knowledge, chat, long-context and multilingual suites (Benchmarks).

## Limits

- The card is a model card, not a technical report: it gives the headline numbers but no per-layer configuration, which is in the published configuration file.
- The card says the context length is up to 1M tokens; the released configuration file sets max_position_embeddings to 262,144, the default from which the card's long-context instructions raise the limit.
