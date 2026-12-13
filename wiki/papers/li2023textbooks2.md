---
type: paper
title: "Textbooks Are All You Need II: phi-1.5 technical report"
authors:
  - "Yuanzhi Li"
  - "Sébastien Bubeck"
  - "Ronen Eldan"
  - "Allie Del Giorno"
  - "Suriya Gunasekar"
  - "Yin Tat Lee"
year: 2023
venue: arXiv preprint
arxiv: "2309.05463"
summary: "Introduces phi-1.5, a 1.3-billion-parameter decoder-only Transformer trained on 30B tokens almost entirely of synthetic textbook-like data and trained for 150B tokens, with common-sense reasoning comparable to models five times larger."
review: draft
---

## What it shows

- Introduces phi-1.5, a 1.3-billion-parameter Transformer language model trained on a dataset of 30 billion tokens consisting almost exclusively of synthetically generated data, with performance on natural language tasks comparable to models 5x larger and surpassing most non-frontier LLMs on grade-school mathematics and basic coding (Abstract; the introduction states the same result as comparable to models ten times its size).
- States the architecture: exactly the same as phi-1, a Transformer with 24 layers, 32 heads of dimension 64 each, rotary embedding with rotary dimension 32, context length 2048, flash-attention for training speed up, and the tokenizer of codegen-mono (Section 2.1).
- States the training data: a combination of phi-1's training data (7B tokens) and newly created synthetic "textbook-like" data (roughly 20B tokens) seeded by 20K selected topics, with the only non-synthetic part being the 6B tokens of filtered code dataset used in phi-1's training (Section 2.2).
- States the training: from random initialization, constant learning rate 2e-4 with no warmup, weight decay 0.1, Adam optimizer with momentum 0.9 and 0.98 and epsilon 1e-7, fp16 with DeepSpeed ZeRO Stage 2, batch size 2048, 150B training tokens with 80% from the newly created synthetic data and 20% from phi-1's training data (Section 2.3).
- Reports that none of its models, phi-1.5, phi-1.5-web-only and phi-1.5-web, have undergone instruction finetuning or RLHF (Section 2.4, Remark).
- Reports benchmark results on common sense reasoning, language understanding, mathematics and coding, with phi-1.5 comparable to Llama2-7B, Falcon-7B and Vicuna-13B on nearly all common sense benchmarks and outperforming all listed models including Llama-65B on coding tasks (Section 3).
- Reports that the adoption of "textbook-like" synthetic data appears to have an attenuating effect on toxic content generation compared to models trained exclusively on internet data, and notes that phi-1.5 is not immune (Section 4).

## Limits

- The report gives the parameter count as 1.3 billion and the architecture only through its identity with phi-1; the numbers of the architecture are read from the configuration file of the released weights.
- The report does not state a licence, a release date or the number of key and value heads of phi-1.5; the model card gives the licence and the training totals. The feed-forward width and the dropout are not stated for phi-1.5 either, but they follow from the architecture the report adopts from phi-1, which the phi-1 paper states as an MLP-inner dimension of 8192 and attention and residual dropout of 0.1.
- The two web-data models phi-1.5-web-only and phi-1.5-web are separate models, not phi-1.5; the report describes them only to probe the value of web data.
