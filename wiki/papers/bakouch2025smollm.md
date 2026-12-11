---
type: paper
title: "SmolLM3: smol, multilingual, long-context reasoner"
authors: [Elie Bakouch, Loubna Ben Allal, Anton Lozhkov, Nouamane Tazi, Lewis Tunstall, Carlos Miguel Patiño, Edward Beeching, Aymeric Roucher, Aksel Joonas Reedi, Quentin Gallouédec, Kashif Rasul, Nathan Habib, Clémentine Fourrier, Hynek Kydlíček, Guilherme Penedo, Hugo Larcher, Mathieu Morlon, Vaibhav Srivastav, Joshua Lochner, Xuan-Son Nguyen, Colin Raffel, Leandro von Werra, Thomas Wolf]
year: 2025
venue: "Hugging Face blog"
url: "https://huggingface.co/blog/smollm3"
summary: Reports the SmolLM3-3B language model, a 3-billion-parameter decoder-only transformer with grouped-query attention and no rotary embedding in every fourth layer, trained on 11.2T tokens and post-trained for switchable reasoning.
aliases: [smollm3report]
review: draft
---

## What it shows

- SmolLM3 is a 3B-parameter decoder-only transformer that follows the Llama architecture with tied input and output embeddings, grouped-query attention with four groups, and NoPE, the removal of the rotary position embedding from every fourth layer (Architecture and training details).
- It is pretrained on 11.2T tokens in three stages whose mixture shifts from 85% web, 12% code and 3% mathematics to 63% web, 24% code and 13% mathematics, with 12% of the web portion multilingual (Data mixture and training stages).
- The pretraining configuration is a global batch of 2.36M tokens with sequences of 4096 tokens, a learning rate of 2e-4, AdamW with `beta_1 = 0.9`, `beta_2 = 0.95` and a weight decay of 0.1, gradient clipping at 1, and the warmup-stable-decay schedule with 2000 warmup steps and a linear decay to zero over the final 10% of the steps, on 384 H100 GPUs for 24 days (Architecture and training details).
- After pretraining, the context is extended from 4k to 64k tokens over 100B additional tokens in two stages, raising the rotary base to 1.5M and then 5M, and YaRN extrapolates at inference to 128k tokens (Long Context extension).
- Reasoning mid-training uses 35B tokens over four epochs, about 140B tokens in all; supervised fine-tuning then uses 1.8B tokens, 1B in non-reasoning mode and 0.8B in reasoning mode, for four epochs; alignment uses Anchored Preference Optimization, a variant of direct preference optimization, on Tulu3 preference pairs and synthetic pairs generated with Qwen3-32B and Qwen3-0.6B (Reasoning Mid-training; Supervised Finetuning; Off-policy model alignment with Anchored Preference Optimization).
- The released instruct checkpoint switches between reasoning and non-reasoning answers with the `/think` and `/no_think` flags of the chat template, and is a linear merge of a model soup of the APO checkpoints with a mid-training checkpoint at weights 0.9 and 0.1 (Building the Chat Template; Model Merging).

## Limits

- The report is a blog post and not a peer-reviewed paper; it gives no head dimension, no placement of the normalization layers, no query-key normalization, no exact parameter count, and no ablation table for the final mixture.
- The parameter count of 3,075,098,624 is read from the safetensors metadata of the released weights, not from the report, which rounds it to 3B.
- The report does not say which feed-forward nonlinearity the blocks use beyond the `silu` that the released configuration names, and it does not state the number of layers, the hidden size, the head counts or the vocabulary, which are read from that configuration.
