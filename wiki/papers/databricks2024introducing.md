---
type: paper
title: "Introducing DBRX: A New State-of-the-Art Open LLM"
authors: [The Databricks AI Research Team]
year: 2024
venue: "Databricks blog"
url: "https://www.databricks.com/blog/introducing-dbrx-new-state-art-open-llm"
summary: Databricks' technical report on DBRX of 27 March 2024, a decoder-only mixture-of-experts language model with 132 billion parameters of which 36 billion act on a token, pretrained on 12 trillion tokens.
aliases: [dbrxreport]
review: draft
---

## What it shows

- DBRX is a transformer-based decoder-only language model trained with next-token prediction, with a fine-grained mixture-of-experts architecture of 132 billion parameters in all and 36 billion active on any input, pretrained on 12 trillion tokens of text and code and with a maximum context length of 32k tokens (What is DBRX?).
- Each mixture-of-experts layer has 16 experts and sends each token to 4 of them, against 8 experts and 2 chosen in Mixtral and Grok-1, which the report says gives 65 times more possible combinations of experts and improves quality (What is DBRX?).
- The model uses rotary position encodings, gated linear units and grouped-query attention, and the tokenizer of GPT-4 as provided by tiktoken (What is DBRX?).
- The pretraining data is 12 trillion tokens of curated text and code, processed with Apache Spark and Databricks notebooks and managed with Unity Catalog, and the data mix is changed during training by curriculum learning (What is DBRX?).
- DBRX was trained on 3072 NVIDIA H100s connected by 3.2 Tbps InfiniBand, and the work of pretraining, post-training, evaluation, red-teaming and refining took three months (How We Built DBRX).
- The weights of DBRX Base and of the fine-tuned DBRX Instruct are released on Hugging Face under an open license (opening section).

## Limits

- The report is a blog post and not a peer-reviewed paper. It gives no number of layers, width, feed-forward width, head counts, head dimension or vocabulary; those are read from the configuration file of the released weights.
- It names no optimizer, learning-rate schedule, batch size or training precision, and it does not state the type or the placement of the normalization layers or the form of the residual connection.
- It reports the parameter counts as 132 billion in all and 36 billion active, without an exact count, and it says nothing of the architecture of the DBRX MoE-A, DBRX MoE-B and DBRX Dense-A models that its efficiency comparison uses.
- It describes DBRX Instruct only as a fine-tuned version of the base model and gives no method or data of its post-training.
