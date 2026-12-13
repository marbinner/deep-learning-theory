---
type: paper
title: "OpenAI o3-mini System Card"
authors: [OpenAI]
year: 2025
venue: "OpenAI"
url: https://cdn.openai.com/o3-mini-system-card-feb10.pdf
aliases: ["o3-mini System Card"]
summary: OpenAI's system card for OpenAI o3-mini of January 2025, with its training data and reasoning training and the safety, preparedness and external-red-teaming evaluations behind its release.
review: draft
---

## What it shows

- Describes the o-series as trained with large-scale reinforcement learning to reason using chain of thought, and says that models in the family think before they answer and can produce a long chain of thought before responding; o3-mini is the latest model in the series and, similarly to OpenAI o1-mini, a faster model particularly effective at coding (Sections 1 and 2).
- Says that o3-mini was pre-trained on diverse datasets, including a mix of publicly available data and custom datasets developed in-house, with filtering to reduce personal information and to keep out harmful or sensitive content (Section 2).
- Reports evaluations of disallowed content, jailbreaks, hallucinations, fairness and bias, instruction hierarchy and jailbreaks through custom developer messages (Section 4), external red teaming with pairwise comparisons and the Gray Swan jailbreak arena (Section 4.3), and Preparedness Framework evaluations of cybersecurity, chemical and biological threat creation, radiological and nuclear threat creation, persuasion and model autonomy (Section 5).
- Says that OpenAI's Safety Advisory Group classified the pre-mitigation o3-mini as Medium risk overall, with Medium risk for persuasion, CBRN and model autonomy and Low risk for cybersecurity, and rated the post-mitigation risk levels the same (Sections 1 and 5).
- Reports multilingual performance on a professionally translated MMLU test set in 14 languages, where o3-mini improves over o1-mini (Section 6).

## Limits

- The card is a safety document and not a technical report: it states no parameter count, no number of layers, width, attention heads or feed-forward configuration, no vocabulary, no context length and no number of pretraining tokens, and no optimizer, learning-rate schedule, batch size or number format, and it publishes no weights, no licence for them and no configuration file.
- It says nothing of the architecture beyond placing o3-mini in the o-series; it does not say how many networks the name covers or how they were built.
- It names no algorithm of the catalogue for the post-training: the training it describes is large-scale reinforcement learning on chains of thought, and deliberative alignment is named only as the approach that teaches the model to reason through safety specifications (Sections 1 and 2).
- Some evaluations are on the `o3-mini-near-final-checkpoint` and not on the launched checkpoint, and the card says that exact production numbers may vary with system updates, final parameters and system prompt (Section 3).
- It reports o3-mini alone and compares it with GPT-4o, o1 and o1-mini, whose values the card says are from the latest versions of those models and may differ from the values published at their launch (Section 3).