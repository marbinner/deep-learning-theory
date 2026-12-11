---
type: paper
title: "Llama 4 Scout model card"
authors: [Meta]
year: 2025
venue: "Hugging Face model card"
url: "https://huggingface.co/meta-llama/Llama-4-Scout-17B-16E"
aliases: ["Llama 4 Scout model card", "meta-llama/Llama-4-Scout-17B-16E"]
summary: The model card of Llama 4 Scout, with the released model's activated and total parameter counts, its input and output modalities, its 10-million-token context, its pre-training data, its release date and its licence.
review: draft
---

## What it shows

- Llama 4 Scout is a 17-billion-parameter model with 16 experts, of which 17 billion parameters are activated and 109 billion are total, with a context length of 10 million tokens (the model information table).
- It takes multilingual text and image as input and returns multilingual text and code, and was pretrained on about 40 trillion tokens of multimodal data from publicly available and licensed sources and from Meta's products and services, with a knowledge cutoff of August 2024 (the model information table and the section on training data).
- It was released on 5 April 2025 under the Llama 4 Community License, and the released weights are BF16 (the model information section and the section on quantization).

## Limits

- The model card gives no depth, width, head counts, expert width or tokenizer size, and no optimizer, learning-rate schedule or batch size.
- The parameter counts are rounded to the billion; the exact total is in the safetensors index of the repository, not in the card.
- The card says that Llama 4 uses a mixture-of-experts architecture and early fusion, but it does not state where the normalization stands or how the blocks are connected.
