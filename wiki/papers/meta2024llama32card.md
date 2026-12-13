---
type: paper
title: "Llama 3.2 model card"
authors: [Meta]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/meta-llama/Llama-3.2-3B"
aliases: ["Llama 3.2 model card"]
summary: The model card of the Llama 3.2 release, with its release date, licence, modalities, parameter counts, context length, pretraining token count and data cutoff, and the pruning, distillation and post-training recipe of the small text models.
review: draft
---

## What it shows

- The Llama 3.2 collection is a set of multilingual large language models in 1B and 3B sizes for text in and text out, pretrained and instruction-tuned, and the card says the instruction-tuned text only models are optimized for multilingual dialogue use cases, including agentic retrieval and summarization tasks, and that they outperform many of the available open source and closed chat models on common industry benchmarks (Model Information).
- Llama 3.2 is an auto-regressive language model that uses an optimized transformer architecture, and the tuned versions use supervised fine-tuning and reinforcement learning with human feedback to align with human preferences for helpfulness and safety (Model Architecture).
- The 1B model has 1.23 billion parameters and the 3B model 3.21 billion; both take multilingual text and return multilingual text and code, have a context length of 128k tokens, use grouped-query attention, share the input and output embeddings, were pretrained on up to 9 trillion tokens, and have a knowledge cutoff of December 2023 (Model Information table).
- Both text-only models were released on 25 September 2024 under the Llama 3.2 Community License, a custom commercial licence, by Meta (Model Release Date; License; Model Developer).
- The models were pretrained on up to 9 trillion tokens of data from publicly available sources, with a pretraining data cutoff of December 2023 (Training Data).
- For the 1B and 3B models, logits from the Llama 3.1 8B and 70B models were incorporated into the pretraining stage as token-level targets, and knowledge distillation was used after pruning to recover performance; in post-training, final chat models were produced by several rounds of alignment on top of the pre-trained model, each involving supervised fine-tuning, rejection sampling and direct preference optimization (Training Data).
- Training used a cumulative 916k GPU hours of H100-80GB computation, of which 460k GPU hours were for the 3B model (Hardware and Software; Training Energy Use).
- Eight languages are officially supported — English, German, French, Italian, Portuguese, Hindi, Spanish and Thai — and the model was trained on a broader collection of languages (Model Information).

## Limits

- The card gives the parameter counts only as 1B (1.23B) and 3B (3.21B), and gives no number of layers, width, feed-forward width, attention heads, key-value heads, head dimension or vocabulary size; those are read from the configuration file of the released weights.
- It gives no pretraining optimizer, learning-rate schedule, batch size or training precision for the 1B and 3B models.
- It does not say from which larger model the 3B model was pruned, and does not state a reasoning mode or name the post-training reinforcement-learning algorithm beyond direct preference optimization.
- It does not state whether the models are trained to predict more than the next token, where the normalization stands relative to each block, or whether queries and keys are normalized.
