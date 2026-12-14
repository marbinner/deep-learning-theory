---
type: paper
title: "Amazon Titan Text Lite and Titan Text Express"
authors: [Amazon]
year: 2023
venue: "AWS AI Service Cards"
url: "https://web.archive.org/web/20260112055411/https://docs.aws.amazon.com/ai/responsible-ai/titan-text/overview.html"
aliases: [Titan Text Service Card]
summary: "The AWS AI Service Card of Amazon Titan Text Lite and Titan Text Express of November 2023: what the models are, their context lengths and languages, their pretraining data and their SFT and RLHF post-training, and their evaluations."
review: draft
---

The service card is published by AWS in its AI Service Cards collection and is not on arXiv. Its original page, https://docs.aws.amazon.com/ai/responsible-ai/titan-text/overview.html, has since been taken down; the `url` above is the Wayback Machine capture that holds it, and the passages quoted in the wiki were copied from that capture, whose text matches the PDF of the card. The card applies to the release of Titan Text Lite and Titan Text Express current as of 29 November 2023.

## What it shows

- Describes Amazon Titan Text as a family of proprietary large language models designed for enterprise use cases, each generating a text completion in response to a text prompt, available through the AWS console and the Amazon Bedrock API as managed subservices (Overview).
- Gives the context length of Titan Text Express as up to 8,000 tokens, well-suited to open-ended text generation, conversational chat and retrieval augmented generation (RAG), and says that at launch the model is optimized for English with multilingual support for more than 100 additional languages available in preview (Intended use cases and limitations).
- Says that the models are generally available for English only, that Titan Text Express is trained on 100+ languages and performs translation tasks if asked, and that its safety guardrails for this release are intended for English only (Languages).
- Describes the pretraining as pre-training the LLM on curated data from a variety of sources, including licensed and proprietary data, open source datasets, and publicly available data where appropriate (Design, Controllability).
- Says that the model weights are adjusted via supervised fine tuning (SFT) and reinforcement learning with human feedback (RLHF) to increase alignment with the design goals, and that safety filters are tuned to block harmful prompts and responses (Design, Controllability).
- Reports evaluations: on an automated harmlessness test Titan Text Express generates 0.14% harmful responses while incorrectly declining 19.65% of control prompts, and on another proprietary dataset human evaluators are on average 88% satisfied with completion harmlessness (Design, Safety); on BoolQ the model reaches 81% accuracy and with RAG performance improves by an average of 55% on automated tests and 34% on human-evaluated tests (Design, Veracity); on the BBQ bias benchmark it has 74% accuracy and a bias score of -1% on ambiguous prompts (Design, Fairness).

## Limits

The card is a safety and evaluation report, not a technical report: it states no parameter count, no architecture beyond "transformer-based generative machine learning", no layer or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, no learning-rate schedule, no batch size and no training precision. It publishes no configuration file and names no licence; the word "proprietary" is the only statement about the weights. The capability and safety figures are AWS's own.