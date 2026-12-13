---
type: paper
title: "Llama 3.2 Vision model card"
authors: [Meta]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/meta-llama/Llama-3.2-11B-Vision"
aliases: ["Llama 3.2 Vision model card", "meta-llama/Llama-3.2-11B-Vision"]
summary: The model card of the Llama 3.2-Vision collection, with the parameter counts, modalities, context, pretraining data, release date, licence and the vision adapter built on Llama 3.1 of the 11B and 90B models.
review: draft
---

## What it shows

- The Llama 3.2-Vision collection is a collection of pretrained and instruction-tuned image reasoning generative models in 11B and 90B sizes, text and images in, text out; the 11B model has 11B parameters (10.6 in brackets), takes text and image input, returns text, has a 128k context, grouped-query attention and 6B image-text pairs of pretraining data with a December 2023 knowledge cutoff (Model Information, the table of the two models).
- Llama 3.2-Vision is built on top of the Llama 3.1 text-only model, an auto-regressive language model with an optimized transformer architecture, and uses a separately trained vision adapter that integrates with the pre-trained Llama 3.1 language model; the adapter consists of a series of cross-attention layers that feed image encoder representations into the core LLM (Model Architecture).
- The tuned versions use supervised fine-tuning (SFT) and reinforcement learning with human feedback (RLHF) to align with human preferences for helpfulness and safety (Model Architecture).
- The model was pretrained on 6B image and text pairs; the instruction tuning data includes publicly available vision instruction datasets and over 3M synthetically generated examples; the pretraining data has a cutoff of December 2023 (Training Data).
- The model was released on 25 September 2024 under the Llama 3.2 Community License, a custom commercial license agreement; for the multimodal models the licence is not granted to individuals domiciled in, or companies with a principal place of business in, the European Union (Model Release Date; License; Acceptable Use Policy).
- For image and text applications, English is the only supported language; for text-only tasks eight languages are officially supported (Supported Languages).

## Limits

- The card gives no number of layers, widths, head counts, feed-forward widths, vision-encoder size or head dimensions; those numbers are not the card's, and the entry reads them from the released configuration file and the released checkpoint, both gated, the first from public copies.
- The card gives the two post-training methods, supervised fine-tuning and reinforcement learning with human feedback, and gives no optimizer, learning-rate schedule, batch size, training precision or training method for the adapter beyond those names; the training factors name only the hardware and infrastructure, and the training-time table only the hours (147K for pretraining, 98K and 896 for fine-tuning, on H100-80GB hardware).
- The card does not state which version of the Llama 3.1 language model the adapter is built on, nor the architecture of the vision encoder.
