---
type: paper
title: "Qwen3.5-27B model card"
authors: [Qwen Team]
year: 2026
aliases: [qwen3.5-27b model card, Qwen3.5-27B model card]
venue: "Hugging Face model card"
url: "https://huggingface.co/Qwen/Qwen3.5-27B"
summary: The model card of Qwen3.5-27B, with the released model's architecture, its multimodal inputs, its context length, its multi-token prediction, its licence and its benchmark scores.
review: draft
---

## What it shows

- The repository holds the post-trained Qwen3.5-27B in the Hugging Face Transformers format, with open weights under the Apache 2.0 licence, and names the Qwen3.5 blog post for further details (repository note; licence; citation).
- The model is a causal language model with a vision encoder, trained in a pre-training and a post-training stage (Model Overview).
- Its language model has 27B parameters, a hidden dimension of 5,120, a padded token embedding of 248,320, 64 layers in a hidden layout of 16 repeats of three Gated DeltaNet blocks and one Gated Attention block, feed-forward blocks of intermediate dimension 17,408, an output of 248,320 tokens, and multi-token prediction trained with multiple steps (Model Overview).
- The Gated DeltaNet blocks have 48 value heads and 16 query-key heads of dimension 128; the Gated Attention blocks have 24 query heads and 4 key-value heads of dimension 256, with a rotary position embedding dimension of 64 (Model Overview).
- The context length is 262,144 tokens natively and extensible to 1,010,000 tokens (Model Overview; Processing Ultra-Long Texts).
- The model takes text, images and video as input and generates text; the Quickstart passes an image as `image_url` content and a video as `video_url` content, and the card reports vision-language and video-understanding benchmarks (Quickstart; Benchmark Results).
- The model thinks before it answers by default, and the card documents obtaining a direct response by setting `enable_thinking` to false in the API parameters (Quickstart).
- The card's citation gives the Qwen Team, February 2026, and the address of the Qwen3.5 blog post (Citation).

## Limits

- The card gives no number of pre-training tokens, no optimizer, no learning-rate schedule, no batch size, no training precision and no description of the pre-training data.
- The card's Qwen3.5 Highlights name reinforcement learning scaled across million-agent environments, but the card gives no post-training recipe for this model; it reports benchmark scores but no training recipe.
- The parameter count is rounded to 27B, and the card does not give the exact total of the released safetensors; the Hub page reports 28B of tensors, which includes the vision encoder.
- The card gives no exact number of vision-encoder parameters beyond its configuration, and no norm placement, query-key normalization or residual-connection form.
