---
type: paper
title: "Learning to reason with LLMs"
authors: [OpenAI]
year: 2024
venue: "OpenAI"
url: "https://openai.com/index/learning-to-reason-with-llms/"
summary: "OpenAI's announcement of OpenAI o1, the first model of the o1 series: trained with large-scale reinforcement learning to reason with a chain of thought, released as o1-preview in September 2024."
review: draft
---

## What it shows

- Announces OpenAI o1 as a new large language model trained with reinforcement learning to perform complex reasoning, which thinks before it answers and can produce a long internal chain of thought before responding to the user (September 12, 2024).
- Says an early version of the model, `OpenAI o1-preview`, was released for immediate use in ChatGPT and to trusted API users, and that the o1 series' performance consistently improves with more reinforcement learning (train-time compute) and with more time spent thinking (test-time compute).
- Says the large-scale reinforcement learning algorithm teaches the model to think productively using its chain of thought in a highly data-efficient training process, and that the constraints on scaling this approach differ substantially from those of LLM pretraining.
- Reports that with vision perception capabilities enabled o1 scored 78.2% on MMMU, and that o1 ranks in the 89th percentile on competitive programming questions (Codeforces), places among the top 500 students in the US in a qualifier for the USA Math Olympiad (AIME), and exceeds human PhD-level accuracy on a benchmark of physics, biology and chemistry problems (GPQA).
- Reports benchmark scores for gpt-4o, o1-preview and o1 on AIME, Codeforces, GPQA Diamond, MATH, MMLU, MMMU and MathVista (Appendix A).
- Says OpenAI decided not to show users the raw chains of thought and instead shows a model-generated summary of the chain of thought for the o1 model series.

## Limits

- The announcement is a product post and not a technical report: it gives no parameter count, architecture, context length, training-token count or optimizer, and no proportions or names of the pretraining data; it names the training method as large-scale reinforcement learning without naming an algorithm.
- The page was read on 11 December 2026; it has been edited since its publication (it now carries the note that o1-preview and o1-mini have been retired from the API and that o1 is deprecated) and quotes are from that reading.