---
type: paper
title: "TinyLlama: An Open-Source Small Language Model"
authors: ["Peiyuan Zhang", "Guangtao Zeng", "Tianduo Wang", "Wei Lu"]
year: 2024
venue: "arXiv preprint; a technical report, as the arXiv comment says"
arxiv: "2401.02385"
summary: Presents TinyLlama, a 1.1B-parameter decoder-only language model on the architecture and tokenizer of Llama 2, pretrained on a SlimPajama and StarCoder blend for about three epochs, 3 trillion tokens in all.
review: draft
---

## What it shows

- Trains a 1.1B-parameter decoder-only Transformer with the architecture and tokenizer of Llama 2 — 22 layers of hidden size 2,048, intermediate hidden size 5,632, context length 2,048, 32 query heads in 4 key-value groups, vocabulary 32,000 (Table 1) — on a 7:3 blend of SlimPajama and StarCoder data of about 950 billion tokens, for approximately three epochs, cumulatively three trillion tokens (Sections 1 and 2.1).
- Pretrains with the autoregressive language modelling objective of Llama 2, AdamW with the decay rates the report writes `$\beta_{1}$` and `$\beta_{2}$` at 0.9 and 0.95, a cosine learning-rate schedule from $4.0\times 10^{-4}$ to $4.0\times 10^{-5}$ with 2,000 warmup steps, batch size 2M tokens, weight decay 0.1 and gradient clipping 1.0, on 16 A100-40G GPUs, reaching 24,000 tokens per second per GPU with FlashAttention-2, FSDP and fused kernels (Sections 2.3 and 2.4).
- Reports that v1.0 outperforms OPT-1.3B and Pythia-1.4B on most commonsense reasoning tasks (average 52.99 versus 51.44 and 51.33) and scores highest on the problem-solving suite (average 19.87), with the largest margin on HumanEval (Section 3, Tables 3 and 4).
- Version 1.1 retrains from scratch after fixing scheduler and data-loading issues, cuts the pretraining tokens from 3 trillion to 2 trillion with a marginal performance gain, and adds a three-stage recipe — basic pretraining on SlimPajama, continual pretraining on domain corpora producing Math&Code and Chinese variants, and a cooldown that raises the batch size from 1.8M to 7.2M tokens (Section 2.5).

## Limits

The report is an empirical technical report: no theorem is proved and the benchmarks are zero-shot or few-shot evaluations with the Language Model Evaluation Harness on tasks of roughly 1B-parameter models only. The Chinese-variant result on English benchmarks is offered as a hypothesis ("We initially hypothesize that involving more code data helps improving the multilingual abilities"), not a finding. Version 1.0 and v1.1 differ in data volume, stage structure and batch size; v1.1 was retrained from scratch after fixing a learning-rate-scheduler bug and data-loading bugs (Section 2.5).
