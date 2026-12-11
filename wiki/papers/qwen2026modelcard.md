---
type: paper
title: "Qwen3.5-397B-A17B model card"
authors: [Qwen Team]
year: 2026
venue: "Hugging Face model card"
url: https://huggingface.co/Qwen/Qwen3.5-397B-A17B
summary: "The model card of Qwen3.5-397B-A17B, with its 60-layer hybrid Gated DeltaNet and gated-attention architecture, 512 experts, 397B total and 17B activated parameters, context length and licence."
aliases: ["Qwen3.5-397B-A17B model card"]
review: draft
---

## What it shows

- Qwen3.5-397B-A17B is a causal language model with a vision encoder, released with open weights after pre-training and post-training, under the Apache 2.0 licence.
- The language model has 397B parameters in total and 17B activated, a hidden dimension of 4096, a padded token embedding of 248320, 60 layers and a padded LM output of 248320.
- Its hidden layout is 15 groups of three Gated DeltaNet blocks followed by one Gated Attention block, each with a mixture of experts.
- Gated DeltaNet has 64 linear attention heads for values and 16 for queries and keys, of head dimension 128. Gated Attention has 32 query heads and 2 key and value heads of dimension 256, with a rotary position embedding dimension of 64.
- Each mixture of experts has 512 experts, 10 routed and 1 shared expert active on a token, and an expert intermediate dimension of 1024.
- The model is trained with multi-step multi-token prediction, and its context length is 262,144 tokens natively, extensible to 1,010,000 tokens.
- It operates in thinking mode by default, and thinking can be disabled through the API parameters; the card says the `/think` and `/nothink` soft switch of Qwen3 is not officially supported.
- The card says that reinforcement learning was scaled across million-agent environments with progressively complex task distributions.
- The card's citation block dates the model and its blog post to February 2026.

## Limits

- The card gives no pretraining token count, data mixture, optimizer, learning-rate schedule, batch size or training precision; of post-training it says only that reinforcement learning was scaled across million-agent environments with progressively complex task distributions.
- It does not state where normalization stands relative to each block, whether queries and keys are normalized before their product, the form of the residual connection, or the routing and load-balancing rule of the mixture of experts.
- The card gives 397B for the language model; the metadata of the released safetensors gives 403,397,928,944 parameters in all, including the vision encoder and the multi-token-prediction module.
- The card reports benchmark scores but no ablation that separates the contributions of the Gated DeltaNet blocks, the gated attention blocks and the mixture of experts.
