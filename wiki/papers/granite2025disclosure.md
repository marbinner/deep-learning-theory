---
type: paper
title: "Granite 4.0 H-Small model disclosure"
authors: [IBM]
year: 2025
venue: "IBM Granite 4.0 language models repository"
url: https://github.com/ibm-granite/granite-4.0-language-models/blob/main/disclosures/granite_4.0_h_small_disclosure.json
aliases: ["Granite 4.0 H-Small model disclosure"]
summary: IBM's structured disclosure of Granite-4.0-H-Small, with the exact parameter count and the layer, expert, head and embedding numbers of the released model.
review: draft
---

## What it shows

- Granite-4.0-H-Small has 32,207,337,984 parameters in all, of which about 9 billion are active, and the architecture is a hybrid mixture of experts of the class GraniteMoeHybridForCausalLM.
- It has 40 layers in a ratio of 4 attention layers to 36 Mamba2 layers, 72 local experts of which 10 are active and 2 are shared, a feed-forward hidden size of 768, a shared-expert hidden size of 1536, 32 attention heads of dimension 128, 8 key and value heads, 128 Mamba2 heads of state size 128, and NoPE positional embeddings.
- The licence is the Apache License 2.0.

## Limits

- The disclosure gives the active parameter count as 0 and only an approximate 9 billion; it does not give the optimizer, the learning rate, the batch size or the precision of training.
- It records a release date of 10/05/2025, that is October 5th in the month/day order that the file's other dates use, while the model card and IBM's announcement give October 2nd, 2025.
