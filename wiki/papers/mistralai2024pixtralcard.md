---
type: paper
title: "Model Card for Pixtral-12B-2409"
authors: [Mistral AI]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/mistralai/Pixtral-12B-2409
aliases: ["Pixtral 12B model card", "Pixtral-12B-2409 card"]
summary: "The model card of Pixtral-12B-2409, Mistral AI's multimodal model of September 2024: 12B parameters plus a 400M-parameter vision encoder, a 128k context, Apache 2.0 weights and benchmark scores."
review: draft
---

## What it shows

- Describes Pixtral-12B-2409 as "a Multimodal Model of 12B parameters plus a 400M parameter vision encoder" (the header of the card).
- Key features: natively multimodal, trained with interleaved image and text data; 12B parameter Multimodal Decoder plus 400M parameter Vision Encoder; supports variable image sizes; leading performance in its weight class on multimodal tasks; maintains state-of-the-art performance on text-only benchmarks; sequence length 128k; Apache 2.0 licence (Key features).
- Reports the scores of the model on MMMU (52.5), Mathvista (58.0), ChartQA (81.8), DocVQA (90.7), VQAv2 (78.6), MM MT-Bench (6.05), Text MT-Bench (7.68), MM IF-Eval (52.7), Text IF-Eval (61.3), MMLU (69.2), Math (48.1) and Human Eval (72.0); the first three tables compare it with open models of its weight class — Qwen2 7B VL, LLaVA-OV 7B, Phi-3 Vision and Phi-3.5 Vision — and the fourth, "Comparison with Closed Source and Larger Models", with closed and larger models (Benchmarks).
- Names the Mistral AI Team and lists its members (The Mistral AI Team).

## Limits

- The card gives no number of layers, width, feed-forward width, attention heads, key-value heads, head dimension or vocabulary size; those are read from the configuration file of the released weights, `params.json`.
- The card gives no training tokens, no optimizer, no schedule, no batch size and no precision of training, and no post-training recipe. Its front matter names the base model `mistralai/Pixtral-12B-Base-2409` — a Hugging Face tag added after the release: the capture of 4 October 2024 has none and its model tree shows only "Finetunes 1 model", while the capture of 7 November 2024 shows "Base model mistralai/Pixtral-12B-Base-2409" — and the base repository was created on 17 October 2024 (Hugging Face API); neither the card nor the base repository describes the fine-tuning method.
- The card states no release date.
