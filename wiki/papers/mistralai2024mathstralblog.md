---
type: paper
title: "MathΣtral"
authors: [Mistral team]
year: 2024
venue: "Mistral AI blog"
url: https://mistral.ai/news/mathstral/
aliases: ["Mathstral announcement", "Mathstral blog post", "mathstralblog"]
summary: "Mistral AI's announcement of Mathstral, dated 16 July 2024: a model specializing in mathematical and scientific tasks that stands on the shoulders of Mistral 7B, with open weights under the Apache 2.0 licence."
review: draft
---

## What it shows

- The announcement opens: as a tribute to Archimedes, whose 2311th anniversary Mistral AI was celebrating that year, it releases its first Mathstral model, a specific 7B model designed for math reasoning and scientific discovery; the model has a 32k context window and is published under the Apache 2.0 license (introductory paragraph, carried by every Wayback capture of the page and absent from the page as it stands now).
- Mathstral is contributed to the science community to bolster efforts in advanced mathematical problems requiring complex, multi-step logical reasoning, and its release was produced in the context of Mistral AI's collaboration with Project Numina (opening paragraph).
- Mathstral stands on the shoulders of Mistral 7B and specializes in STEM subjects; it achieves state-of-the-art reasoning capacities in its size category across various industry-standard benchmarks, in particular 56.6% on MATH and 63.47% on MMLU (second paragraph).
- It is an example of the performance/speed tradeoffs achieved when building models for specific purposes (fourth paragraph).
- With more inference-time computation it scores 68.37% on MATH with majority voting and 74.59% with a strong reward model among 64 candidates (fifth paragraph).
- It is an instructed model, its weights are hosted on Hugging Face at mistralai/mathstral-7B-v0.1, and it can be run with mistral-inference and adapted with mistral-finetune (sixth paragraph).
- The announcement is dated July 16, 2024, and its title block carries the by-line "Mistral AI team" (every Wayback capture of 2024 and of 2025 and the capture of 23 October 2026); the page as it stands now reads "By Mistral team" (the capture of 9 November 2026 onwards).

## Limits

- The announcement gives two architectural numbers and no more: the 7B size and the 32k context window of the introductory paragraph. It gives no number of layers, widths, attention heads, key-value heads, head dimension or vocabulary size; those are read from the configuration file of the released weights.
- It names no technical report on arXiv, no number of training tokens, no optimizer, no learning-rate schedule, no batch size, no training precision and no pretraining data. The licence it does state is the Apache 2.0 of the introductory paragraph.
- It states no post-training recipe; it says only that the model is an instructed model and stands on the shoulders of Mistral 7B.