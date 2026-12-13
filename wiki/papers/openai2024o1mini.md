---
type: paper
title: "OpenAI o1-mini"
authors: [OpenAI]
year: 2024
venue: "OpenAI"
url: "https://openai.com/index/openai-o1-mini-advancing-cost-efficient-reasoning/"
summary: "OpenAI's announcement of OpenAI o1-mini, the smaller, cost-efficient reasoning model of September 2024: optimized for STEM reasoning during pretraining and trained with the same high-compute reinforcement-learning pipeline as OpenAI o1."
review: draft
---

## What it shows

- Announces OpenAI o1-mini as a cost-efficient reasoning model that excels at STEM, especially math and coding, and that OpenAI expects will serve as a faster, cost-effective model for applications that require reasoning without broad world knowledge (September 12, 2024).
- Says o1-mini was launched to tier 5 API users at a cost 80% lower than OpenAI o1-preview, and that ChatGPT Plus, Team, Enterprise and Edu users could use it as an alternative to o1-preview with higher rate limits and lower latency.
- Says o1-mini is a smaller model optimized for STEM reasoning during pretraining and, after training with the same high-compute reinforcement-learning (RL) pipeline as o1, achieves comparable performance on many useful reasoning tasks while being significantly more cost efficient.
- Reports that on the high-school AIME math competition o1-mini scores 70.0%, competitive with o1 (74.4%) and above o1-preview (44.6%), and that on Codeforces it achieves 1650 Elo, competitive with o1 (1673) and above o1-preview (1258); it also reports scores on HumanEval, cybersecurity capture-the-flag challenges, GPQA, MMLU, MATH-500 and a human-preference comparison against GPT-4o.
- Says o1-mini is trained using the same alignment and safety techniques as o1-preview and reports 59% higher jailbreak robustness than GPT-4o on an internal version of the StrongREJECT dataset.
- Says that, due to its specialization on STEM reasoning, o1-mini's factual knowledge on non-STEM topics is comparable to small LLMs such as GPT-4o mini, and that OpenAI planned to improve these limitations and to experiment with extending the model to other modalities.

## Limits

- The announcement is a product post and not a technical report: it gives no parameter count, no architecture, no context length, no training-token count, no optimizer and no proportions or names of the pretraining data, and it names the training method as the same high-compute reinforcement-learning pipeline as o1 without naming an algorithm.
- The page was read on 13 December 2026; it has been edited since its publication (it now carries the note that o1-mini has been retired from the API) and quotes are from that reading.