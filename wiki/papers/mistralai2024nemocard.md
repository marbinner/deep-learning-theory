---
type: paper
title: "Model Card for Mistral-Nemo-Base-2407"
authors: [Mistral AI]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/mistralai/Mistral-Nemo-Base-2407
aliases: ["Mistral NeMo base model card", "Mistral-Nemo-Base-2407 card"]
summary: "The model card of Mistral-Nemo-Base-2407, the base weights of Mistral AI and NVIDIA's Mistral NeMo: its architecture, its 128k-token context, its licence and its benchmark scores."
review: draft
---

## What it shows

- Describes Mistral-Nemo-Base-2407 as a pre-trained generative text model of 12B parameters trained jointly by Mistral AI and NVIDIA, released under the Apache 2 licence (Model Card for Mistral-Nemo-Base-2407; Key features).
- Gives the architecture choices: 40 layers, a model dimension of 5,120, a head dimension of 128, a hidden dimension of 14,436, the SwiGLU activation function, 32 heads, 8 key and value heads with grouped-query attention, a vocabulary of 2^17, about 128k tokens, and rotary embeddings with theta of 1M (Model Architecture).
- Says it is trained with a 128k context window and on a large proportion of multilingual and code data, and that it is a drop-in replacement of Mistral 7B (Key features).
- Reports the scores of the base model on HellaSwag, Winogrande, OpenBookQA, CommonSenseQA, TruthfulQA, MMLU, TriviaQA and NaturalQuestions, and on multilingual MMLU in eight languages (Main Benchmarks; Multilingual Benchmarks).
- Recommends a temperature of 0.3 for this model, and lists the Mistral AI Team (Usage; The Mistral AI Team).

## Limits

- The card gives the parameter count only as 12B; the exact count is the one that Hugging Face reports for the BF16 safetensors of the repository.
- Its hidden dimension of 14,436 differs from the 14,336 of the configuration file of the same repository; the entry follows the configuration, which describes the released weights.
- It gives no pretraining token count, no optimizer, no schedule, no batch size and no training precision, and no post-training recipe.
- It states no placement of the normalization layers, no residual connections and no normalization of queries and keys.
