---
type: paper
title: "Llama 4 model card"
authors: [Meta]
year: 2025
venue: "Hugging Face model card"
url: "https://huggingface.co/meta-llama/Llama-4-Maverick-17B-128E"
summary: The model card of Llama 4 Maverick, with its release date, licence, input modalities, parameter counts, context length, pretraining token count and training data.
aliases: ["Llama 4 model card"]
review: draft
---

## What it shows

- Llama 4 Maverick is a natively multimodal mixture-of-experts model that takes multilingual text and images and returns multilingual text and code, released on 5 April 2025 under the Llama 4 Community License (Model Information table).
- The card gives 17 billion activated parameters and 400 billion total parameters, a context length of one million tokens and about 22 trillion pretraining tokens, with a data cutoff of August 2024 (Model Information table; Training Data).
- The pretraining data is a mix of publicly available and licensed data and information from Meta's products and services, including public posts from Instagram and Facebook and people's interactions with Meta AI, in 200 languages (Model Information table; Training Data; Intended Use).
- The released weights are provided in BF16 and in an FP8 quantized form (Quantization).

## Limits

- The card gives no number of layers, width, attention heads, vocabulary size or expert width; those are read from the configuration file of the released weights.
- The parameter counts are rounded to the billion, and the card does not say whether the vision encoder is included in the 400 billion total; the file listing of the release counts 401,583,781,376 parameters in all.
- The card reports no optimizer, learning-rate schedule or batch size for pretraining, and no ablation of the architecture.
