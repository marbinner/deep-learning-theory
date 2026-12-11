---
type: paper
title: "Qwen3.8-27B model card"
authors: [Qwen Team]
year: 2026
aliases: [qwen38modelcard, qwen3.8-27b model card, Qwen3.8-27B model card]
venue: "Hugging Face model card"
url: "https://huggingface.co/Qwen/Qwen3.8-27B"
summary: "The model card of Qwen3.8-27B, a dense vision-language model of 27 billion parameters with a hybrid Gated DeltaNet and gated-attention layout, a 262,144-token context and switchable thinking."
review: draft
---

## What it shows

- Presents Qwen3.8-27B, a dense causal language model with a vision encoder, of 27 billion parameters, with 64 layers, a hidden dimension of 5120, a vocabulary of 248,320 tokens, a feed-forward width of 17,408 and a context of 262,144 tokens that is extensible to 1,000,000 (Model Overview; Best Practices).
- Gives the hidden layout as 16 repetitions of three Gated DeltaNet blocks and one Gated Attention block: the Gated DeltaNet has 48 value heads and 16 query and key heads of dimension 128, and the Gated Attention has 24 query heads and 4 key and value heads of dimension 256, of which 64 dimensions carry the rotary position embedding (Model Overview).
- Reports that the model is trained with multi-token prediction (Model Overview).
- States that it is a native vision-language model that understands images and videos, with thinking on by default and switchable off per request, a `reasoning_effort` of xhigh, medium or low, and preserved thinking across turns (Qwen3.8 Highlights; API Usage).
- Reports benchmark scores, among them 61.7 on SWE-bench Pro, 89.2 on GPQA Diamond, 90.3 on LiveCodeBench v6, 84.3 on OSWorld-Verified and 94.6 on MathVision in the setting the card labels "With CI" (Benchmark Results).
- Gives the licence as Apache-2.0 and cites the Qwen3.8 announcement of August 2026 (repository header; Citation).

## Limits

- The card gives no number of training tokens, no pretraining data, and no optimizer, learning-rate schedule, batch size or training precision, and no post-training recipe.
- It does not say where the normalization stands, what the residual connections are, whether queries and keys are normalized, or which activation the feed-forward blocks use; where the configuration file states one of these, the entry of the catalogue reads it there.
- It gives the parameter count as 27B for the language model; the exact count of the released weights, which include the vision encoder and the multi-token-prediction block, is in the safetensors metadata of the repository.
- It reports benchmark scores run in the authors' own harnesses, with the prompts and settings listed in the notes under each table; for MathVision, Qwen3.8-27B receives a fixed prompt while the baselines get the higher of two prompt variants.
