---
type: paper
title: "Announcing Pixtral 12B"
authors: [Mistral AI team]
year: 2024
venue: "Mistral AI blog"
url: https://mistral.ai/news/pixtral-12b/
aliases: ["Pixtral 12B announcement", "Pixtral 12B blog post"]
summary: "Mistral AI's announcement of Pixtral 12B, dated 17 September 2024: a natively multimodal 12B-parameter model with a 400M-parameter vision encoder, a 128k-token context and Apache 2.0 weights, built on Mistral Nemo."
review: draft
---

## What it shows

- Pixtral 12B is natively multimodal, trained with interleaved image and text data, and the announcement says it excels in instruction following while maintaining state-of-the-art performance on text-only benchmarks ("Pixtral 12B in short").
- Its architecture is a new 400M-parameter vision encoder trained from scratch and a 12B-parameter multimodal decoder based on Mistral Nemo; it supports variable image sizes and aspect ratios and multiple images in the long context window of 128k tokens ("Pixtral 12B in short").
- Pixtral is trained to understand both natural images and documents, and reaches 52.5% on the MMMU reasoning benchmark with chain-of-thought prompts, which the announcement says surpasses a number of larger models; it is able to ingest images at their natural resolution and aspect ratio, and can process any number of images in its long context window of 128K tokens (the paragraph after "Pixtral 12B in short", before "Performance"; the card gives the same number under "MMMU (CoT)").
- It was trained to be a drop-in replacement for Mistral Nemo 12B, and its key distinguishing factor is best-in-class multimodal reasoning without compromising on key text capabilities such as instruction following, coding and math (Performance).
- The final architecture has two components: the Vision Encoder, which tokenizes images, and a Multimodal Transformer Decoder, which predicts the next text token given a sequence of text and images; the model is trained to predict the next text token on interleaved image and text data (Final architecture).
- Images pass through the vision encoder at their native resolution and aspect ratio, converting them into image tokens for each 16×16 patch, flattened to create a sequence with `[IMG BREAK]` and `[IMG END]` tokens added between rows and at the end of the image (Variable image size).
- The licence is Apache 2.0, and the model can be tried on La Plateforme or on Le Chat ("Use:").

## Limits

- The announcement gives no number of layers, width, feed-forward width, attention heads, key-value heads, head dimension or vocabulary size; those are read from the configuration file of the released weights.
- It names no technical report on arXiv, and gives no number of training tokens, no optimizer, no learning-rate schedule, no batch size, no training precision and no pretraining data.
- It states no post-training recipe and no data beyond "interleaved image and text data"; the model card of the instruction-tuned checkpoint does not describe its post-training either.
- The announcement is dated 17 September 2024 and its title block carries the by-line "Mistral AI team" (every Wayback capture of 2024 and of 2025); the page as it stands now reads "By Mistral team".
