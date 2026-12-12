---
type: paper
title: "QwQ-32B: Embracing the Power of Reinforcement Learning"
aliases: ["QwQ-32B announcement"]
authors: [Qwen Team]
year: 2025
venue: "Qwen blog"
url: https://qwenlm.github.io/blog/qwq-32b/
summary: Announces QwQ-32B, a 32-billion-parameter reasoning model post-trained from a cold-start checkpoint by scaled reinforcement learning with outcome-based rewards, and reports its benchmark performance.
review: draft
---

## What it shows

- QwQ-32B is a reasoning language model of 32 billion parameters, released with open weights under the Apache 2.0 licence, whose performance the post says is comparable to DeepSeek-R1, a model of 671 billion parameters with 37 billion activated.
- It is post-trained from a cold-start checkpoint by a reinforcement-learning scaling approach driven by outcome-based rewards, in two stages: first for mathematics and coding, with an accuracy verifier for mathematics and a code execution server for code, and then for general capabilities with a general reward model and rule-based verifiers.
- Agent-related capabilities are integrated into the reasoning model, so that it can use tools and adapt its reasoning to feedback from the environment.
- The post reports benchmark results for mathematical reasoning, coding and general problem-solving in a figure, comparing the model with DeepSeek-R1-Distilled-Qwen-32B, DeepSeek-R1-Distilled-Llama-70B, o1-mini and DeepSeek-R1.

## Limits

- The post gives no architecture: no depth, width, head count, activation, normalization, positional encoding, vocabulary or context length.
- It gives no pretraining token count or data, no optimizer, learning-rate schedule, batch size or numerical precision for either pretraining or the reinforcement learning, and it names no reinforcement-learning algorithm.
- It does not give the number of reinforcement-learning steps, the size of the cold-start data, or the reward model's training data.
- The benchmark results are shown only in a figure, with no table of numbers and no description of the evaluation protocol.
- It gives no release date beyond the date of the post, 6 March 2025.
