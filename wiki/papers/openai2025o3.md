---
type: paper
title: "OpenAI o3 and o4-mini System Card"
authors: [OpenAI]
year: 2025
venue: "OpenAI"
url: https://cdn.openai.com/pdf/2221c875-02dc-4789-800b-e7758f3722c1/o3-and-o4-mini-system-card.pdf
aliases: ["OpenAI o3 System Card", "o3 and o4-mini System Card"]
summary: OpenAI's system card for OpenAI o3 and o4-mini of April 2025, with their training data and reasoning training and the safety, preparedness and third-party evaluations behind their release.
review: draft
---

## What it shows

- Describes OpenAI o3 and OpenAI o4-mini as models that combine reasoning with full tool capabilities — web browsing, Python, image and file analysis, image generation, canvas, automations, file search and memory — and says that the models use tools in their chains of thought, for example by cropping or transforming images, searching the web, or using Python to analyze data during their thought process (Section 1).
- Says that the OpenAI o-series models are trained with large-scale reinforcement learning on chains of thought (Section 1), that models in the o-series are trained to think before they answer and can produce a long internal chain of thought before responding, and that through training they learn to refine their thinking process, try different strategies and recognize their mistakes (Section 2).
- Says that the models can reason about OpenAI's safety policies in context when responding to potentially unsafe prompts, through deliberative alignment, and that this is the first launch and system card released under Version 2 of the Preparedness Framework, in which OpenAI's Safety Advisory Group determined that o3 and o4-mini do not reach the High threshold in any of its three Tracked Categories: Biological and Chemical Capability, Cybersecurity, and AI Self-improvement (Section 1).
- Says that, like OpenAI's other o-series models, o3 and o4-mini were trained on diverse datasets, including information that is publicly available on the internet, information that OpenAI partners with third parties to access, and information that its users or human trainers and researchers provide or generate, and that the data pipeline filters the data for quality and to reduce personal information and harmful or sensitive content (Section 2).
- Reports evaluations of disallowed content, jailbreaks, hallucinations, multimodal refusals, vision vulnerabilities, person identification and ungrounded inference, fairness and bias, jailbreaks through custom developer messages, and image generation (Section 3); third-party assessments by METR, Apollo Research and Pattern Labs, and early access for the U.S. AI Safety Institute and the U.K. AI Security Institute (Section 3.9); and the Preparedness evaluations of biological and chemical, cybersecurity and AI self-improvement capability (Section 4).
- Reports a multilingual evaluation on MMLU, whose test set professional translators translated into 13 languages, in which o3 improves on o1 (Section 5).

## Limits

- The card is a safety document and not a technical report: it states no parameter count, no number of layers, width, attention heads or feed-forward configuration, no vocabulary, no context length and no number of pretraining tokens, and no optimizer, learning-rate schedule, batch size or number format, and it publishes no weights, no licence for them and no configuration file.
- It says nothing of the architecture beyond placing the models in the o-series; it does not say how many networks the name covers or how they were built.
- It names no algorithm of the catalogue for the post-training: the training it describes is large-scale reinforcement learning on chains of thought, and deliberative alignment is named only as the approach that teaches the model to reason through safety specifications (Sections 1 and 2).
- Most of the evaluations are OpenAI's own, run on checkpoints of o3 and o4-mini, and the METR assessment is OpenAI's summary of METR's report (Section 3.9.1); the card says that comparison values from live models such as o1 come from the latest versions of those models and may differ from the values published at launch (Section 2).
- It reports o3 and o4-mini together, and most tables give a column for each; a few results are stated for one model only.
