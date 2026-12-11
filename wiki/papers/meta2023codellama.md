---
type: paper
title: "Introducing Code Llama, a state-of-the-art large language model for coding"
authors: [Meta]
year: 2023
venue: "Meta AI blog"
url: "https://ai.meta.com/blog/code-llama-large-language-model-coding/"
aliases: ["Code Llama announcement"]
summary: Meta's announcement of Code Llama on 24 August 2023, which gives the release date, the Llama 2 community licence and the four sizes of the family.
review: draft
---

## What it shows

- Meta released Code Llama on 24 August 2023 under the same community licence as Llama 2 (the date of the post; the introduction).
- The family has four sizes, 7B, 13B, 34B and 70B parameters, each trained on 500B tokens of code and code-related data except the 70B model, which is trained on 1T tokens (the section on how Code Llama works).
- The 7B and 13B base and instruct models are trained with fill-in-the-middle capability, and the models are trained on sequences of 16,000 tokens and show improvements on inputs of up to 100,000 tokens (the section on how Code Llama works).
- Code Llama is built on top of Llama 2, and the post reports 53.7% on HumanEval and 56.2% on MBPP for the 34B model (the sections on how Code Llama works and on evaluating its performance).

## Limits

- The post is an announcement and gives no architecture, optimizer, schedule or training precision.
- It reports benchmark scores without the evaluation protocol, which the technical report gives.
