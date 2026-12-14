---
type: paper
title: "AWS AI Service Cards — Amazon Titan Text Premier"
authors: [Amazon Web Services]
year: 2024
venue: "AWS documentation"
url: "https://web.archive.org/web/20240903223635/https://aws.amazon.com/machine-learning/responsible-machine-learning/titan-text-premier/"
aliases: ["Titan Text Premier service card", "Titan Text Premier AI Service Card"]
summary: "The AWS AI Service Card of 7 May 2024 for Amazon Titan Text Premier, a proprietary transformer LLM for enterprise text generation, post-trained with supervised fine-tuning and RLHF."
review: draft
---

The service card is a page of AWS's responsible-machine-learning documentation, not a paper on arXiv, and AWS has taken the page down: its address `https://aws.amazon.com/machine-learning/responsible-machine-learning/titan-text-premier/`, the one the launch post of 7 May 2024 links to ([[amazon2024titanlaunch]]), now redirects to a documentation page that answers 404. The card was read from the Wayback Machine capture of 3 September 2024, which is the `url` of this note; the tool does not read aws.amazon.com, so `dlt verify` cannot compare its quotes with the card, and they were copied from the rendered page and compared with it by hand.

## What it shows

- Amazon Titan Text is a family of proprietary large language models designed for enterprise use cases; each LLM generates a text completion in response to a text prompt, for tasks such as content creation, summarization, information extraction and question answering. Each LLM is a managed subservice of Amazon Bedrock, used through the Console and the Bedrock API (Overview).
- Following Titan Text Lite and Titan Text Express, Titan Text Premier is the latest LLM in the family; of the three it is the most capable model, with the highest cost per inference, Titan Text Lite the most compact with the lowest cost, and Titan Text Express in between (Overview).
- The card applies to the release of Titan Text Premier current as of 7 May 2024.
- The Titan Text LLMs perform token inference using transformer-based generative machine learning: given a prompt they predict the next most likely token, append it and iterate until a stopping condition (Overview, Design).
- The model's weights are adjusted via supervised fine-tuning (SFT) and reinforcement learning with human feedback (RLHF) to align the Titan Text LLMs with AWS's design goals, on top of pre-training on curated data from licensed and proprietary data, open-source datasets and publicly available data where appropriate (Design, "Controllability").
- Titan Text Premier has a context length of up to 32K tokens and is optimized for English (Intended use cases).
- It is released as generally available for English only; although trained on multilingual text, its safety features for this release are intended for English use (Intended use cases, "Languages").
- The Titan LLM training corpus does not cover all dialects, cultures, geographies and time periods, and AWS does not define a cutoff date for Titan Text training (Intended use cases, "Coverage").
- Six core capabilities: text generation, dialog, in-context learning, retrieval augmented generation, orchestration and customization, where customization is training a base Titan LLM on labeled data (fine-tuning); a customized model is only available to the customer that customized it, and customers can fine-tune the Premier model on their own labeled data (Intended use cases).
- Reports responsible-AI evaluations of the model: 90% accuracy on BoolQ, 72% accuracy on CivilComments toxicity classification, 91% accuracy on BBQ with a bias score of 4.6% for prompts BBQ identifies as ambiguous, robustness scores of 0.80 on NaturalQuestions (open-book) and 0.96 on IMDB Review, and 84% task success on a benchmark set of 176 complex conversations; it benchmarks against publicly available HELM datasets, proprietary datasets and proxies for anticipated customer use cases (Design).

## Limits

- The card is a product and responsibility document, not a technical report: it gives no parameter count, no layer, width, head, vocabulary or expert counts, no number of pre-training tokens, no optimizer, learning-rate schedule, batch size or number format, and no configuration file.
- It names no token-mixer entry, no positional encoding, no activation, no normalization and no residual-connection scheme beyond "transformer-based".
- The card never says whether the weights are published; the word "proprietary" and the model being a managed subservice of Amazon Bedrock used through the Console and the Bedrock API are its only statements bearing on the weights, and there is no licence to record and no licence page for the model.
- It says nothing about distillation, and names no RL algorithm under RLHF (no PPO, DPO or the like), nor any reasoning mode.
