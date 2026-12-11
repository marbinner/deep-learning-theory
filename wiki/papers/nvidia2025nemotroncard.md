---
type: paper
title: "NVIDIA-Nemotron-3-Nano-30B-A3B-BF16"
aliases: ["NVIDIA Nemotron 3 Nano 30B-A3B model card"]
authors: [NVIDIA]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/nvidia/NVIDIA-Nemotron-3-Nano-30B-A3B-BF16
summary: "The model card of NVIDIA's Nemotron 3 Nano 30B-A3B, with its release date, licence, architecture, training stages and context length."
review: draft
---

## What it shows

- The model was released on December 15, 2025, with open weights under the NVIDIA Nemotron Open Model License; it takes text as input and returns text, with a maximum input and output size of one million tokens.
- Its architecture is a hybrid mixture of experts: 52 layers, 23 Mamba-2 layers and 23 mixture-of-experts layers, and 6 attention layers, each mixture-of-experts layer holding 128 routed experts and 1 shared expert, with 6 experts activated per token; the attention is grouped-query attention with 2 groups.
- The card gives 30 billion parameters in total and 3.5 billion active parameters.
- Pretraining used 25 trillion tokens, a batch size of 3072 and the warmup-stable-decay schedule, with 8 billion tokens of warm-up, a peak rate of 0.001 and a minimum rate of 0.00001; the model was then fine-tuned and trained with multi-environment reinforcement learning with synchronous GRPO and with RLHF against a generative reward model.
- The model supports a context of up to one million tokens, although the Hugging Face configuration defaults to 256 thousand because of the memory a longer context takes.

## Limits

- The card rounds the parameter counts to 30 billion in all and 3.5 billion active, where the technical report gives 31.6 billion and 3.2 billion, 3.6 billion including the embeddings.
- It gives no vocabulary, head dimension, expert width or number of training tokens per stage beyond the total.
- It is the developer's card, with the developer's evaluations, not an independent account.
