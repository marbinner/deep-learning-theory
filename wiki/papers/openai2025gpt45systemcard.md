---
type: paper
title: "OpenAI GPT-4.5 System Card"
authors:
  - "OpenAI"
year: 2025
venue: "OpenAI"
url: "https://cdn.openai.com/gpt-4-5-system-card-2272025.pdf"
aliases: ["GPT-4.5 System Card"]
summary: "OpenAI's system card for GPT-4.5, a research preview released on 27 February 2025: what the model is, its training data and post-training, and its safety evaluations, with no architecture or size."
review: draft
---

## What it shows

- Says that GPT-4.5 is a research preview of OpenAI's largest and most knowledgeable model at the time, which builds on GPT-4o and scales pre-training further, and that it was trained with new supervision techniques combined with traditional methods like supervised fine-tuning and reinforcement learning from human feedback, similar to those used for GPT-4o (Section 1).
- Says that GPT-4.5 is OpenAI's next step in scaling the unsupervised learning paradigm: scaling unsupervised learning increases world model accuracy, decreases hallucination rates and improves associative thinking, as against scaling chain-of-thought reasoning (Section 2).
- Says that OpenAI developed new, scalable alignment techniques that enable training larger and more powerful models with data derived from smaller models, and that these improved GPT-4.5's steerability, understanding of nuance and natural conversation (Section 2).
- Says that GPT-4.5 was pre-trained and post-trained on diverse datasets, including a mix of publicly available data, proprietary data from data partnerships and custom datasets developed in-house, with filtering to maintain data quality and mitigate risks (Section 2).
- Reports the safety evaluations behind the release: disallowed content and overrefusal, jailbreak robustness, hallucinations on PersonQA, the BBQ bias evaluation, instruction-hierarchy training, red teaming evaluations, and third-party assessments by Apollo Research and METR, whose time-horizon score for GPT-4.5 it reports as around 30 minutes (Sections 3 and 3.4).
- Reports the Preparedness Framework evaluations and the Safety Advisory Group's classification of GPT-4.5 as overall medium risk, including medium risk for CBRN (chemical, biological, radiological and nuclear threat creation) and persuasion and low for cybersecurity and model autonomy (Section 4).
- Reports multilingual performance on MMLU's test set translated by professional human translators into 14 languages, where GPT-4.5 outperforms GPT-4o; Table 16 lists 15 rows, the 14 translated languages plus untranslated English (Section 5).

## Limits

- The card is a safety evaluation and not a technical report: it states no parameter count, no number of layers, width, attention heads or feed-forward configuration, no vocabulary, no context length and no number of pretraining tokens, no optimizer, learning-rate schedule, batch size or number format, and it publishes no weights, no licence for them and no configuration file.
- It names supervised fine-tuning and reinforcement learning from human feedback as the traditional post-training methods it combines with new supervision techniques, and names no algorithm of the catalogue beyond those two; it does not say which reinforcement learning algorithm trains the policy.
- It gives the model's input modalities only indirectly: it evaluates multimodal refusal with text and image input, and the announcement adds that the API supports vision through image inputs.
- It is dated 27 February 2025, the day of the release it accompanies, and gives no separate release date.
- The card asks to be cited as "OpenAI (2025)"; its authorship section lists foundational contributors, core contributors, contributors and leadership under research, scaling, safety systems and deployment, and the note gives the corporate author that the card's own title page and citation instruction name.
