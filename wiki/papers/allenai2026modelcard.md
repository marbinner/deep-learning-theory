---
type: paper
title: "Olmo Hybrid 7B model card"
authors: [Allen Institute for AI]
year: 2026
venue: "Hugging Face model card"
url: "https://huggingface.co/allenai/Olmo-Hybrid-7B"
summary: The model card of Olmo Hybrid 7B, with its architecture, its training data and token budget, its licence and its release.
review: draft
---

## What it shows

- Olmo Hybrid is a 7B hybrid model of the Olmo family: 32 layers, a hidden size of 3840, 30 query heads, 30 key-value heads and 30 gated DeltaNet heads, a context length of 65,536 tokens and 5.50 trillion training tokens (Model Details, architecture table).
- Three of every four layers use gated DeltaNet heads in place of attention heads, and each head is extended with negative eigenvalues; the head dimension is 128 (Model Details).
- The first training stage uses the `dolma3_6T_mix` dataset for 5.50T tokens, mid-training the `dolma3_dolmino_mix-100B-1025` dataset for 100B tokens and long-context extension the `dolma3_longmino_mix-50B-1025` dataset for 50B tokens (Model Details, training stages).
- The model is developed by the Allen Institute for AI (Ai2), takes English text, and is released under the Apache 2.0 licence (Model Description and License).
- The base checkpoint is `allenai/Olmo-Hybrid-7B`; the card also lists post-trained Think and Instruct variants (Model Details, core models).
- The card reports that the hybrid model shows roughly twice the data efficiency of Olmo 3 on core evaluations (Model Details).

## Limits

- The card gives no pretraining optimizer, batch size or training precision, and no exact parameter count; it gives the number of layers, the hidden size, the head counts and the token budget, and the configuration file of the repository holds the rest of the architectural numbers. Its fine-tuning example overrides the learning rate to 3e-4 as a command-line option, not as the configured value.
- The card gives no release date; the repository record dates its creation to 28 January 2026.
- The card reports the architecture and the evaluation scores but not the number of training FLOPs.
