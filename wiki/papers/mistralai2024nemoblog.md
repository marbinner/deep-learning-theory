---
type: paper
title: "Mistral NeMo"
authors: [Mistral team]
year: 2024
venue: "Mistral AI blog"
url: https://mistral.ai/news/mistral-nemo/
aliases: ["Mistral NeMo announcement", "Mistral NeMo blog post"]
summary: "Mistral AI's announcement of Mistral NeMo, dated 18 July 2024: a 12B model built with NVIDIA, with a 128k-token context, the Tekken tokenizer, Apache 2.0 weights and an instruction-tuned checkpoint."
review: draft
---

## What it shows

- Mistral NeMo is a 12B model built in collaboration with NVIDIA, with a context window of up to 128k tokens, released on 18 July 2024 with a pre-trained base checkpoint and an instruction-tuned checkpoint under the Apache 2.0 licence (opening paragraphs).
- It relies on standard architecture and is a drop-in replacement in any system using Mistral 7B; its reasoning, world knowledge and coding accuracy are given as state of the art in its size category (opening paragraphs).
- It was trained with quantisation awareness, which the announcement says enables FP8 inference without any loss of performance (opening paragraphs).
- It is multilingual, described as particularly strong in English, French, German, Spanish, Italian, Portuguese, Chinese, Japanese, Korean, Arabic and Hindi, and it is trained on function calling (Multilingual Model for the Masses).
- It uses Tekken, a new tokenizer based on Tiktoken, trained on more than 100 languages, which the announcement reports as about 30% more efficient than the SentencePiece tokenizer of previous Mistral models at compressing source code, Chinese, Italian, French, German, Spanish and Russian, twice as efficient on Korean and three times on Arabic, and more proficient than the Llama 3 tokenizer for about 85% of languages (Tekken, a more efficient tokenizer).
- It underwent an advanced fine-tuning and alignment phase, after which the announcement reports that it is much better than Mistral 7B at following precise instructions, reasoning, handling multi-turn conversations and generating code (Instruction fine-tuning).
- The weights are on Hugging Face for the base and the instruction-tuned model, and the model is served on la Plateforme as `open-mistral-nemo-2407` and as an NVIDIA NIM microservice (Links).

## Limits

- The announcement gives no number of layers, width, feed-forward width, attention heads, key-value heads, head dimension or vocabulary size; those numbers are read from the configuration and the model card of the released weights.
- It gives no pretraining token count, no optimizer, no learning-rate schedule, no batch size and no training precision; it says only that the model was trained with quantisation awareness.
- It names no technical report on arXiv, and it states no post-training recipe beyond an "advanced fine-tuning and alignment phase"; the base checkpoint that this wiki's entry is about has no disclosed post-training.
