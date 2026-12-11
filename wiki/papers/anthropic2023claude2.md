---
type: paper
title: "Claude 2 announcement"
authors: [Anthropic]
year: 2023
venue: "Anthropic"
url: "https://www.anthropic.com/news/claude-2"
aliases: ["Anthropic 2023 announcement"]
summary: "Announces Claude 2, Anthropic's model of July 2023, with a 100K-token input, longer responses, improved coding, math and reasoning results against Claude 1.3, and safety improvements."
review: draft
---

The title of this note names the paper it cites, "Claude 2" (Anthropic, 11 July 2023), and the model the paper announces has that name of its own: [[Claude 2]]. A note's name and title are unique in the wiki, and the paper's title cannot be written here as it is, so the display title describes the paper instead.

## What it shows

- Announces Claude 2 as Anthropic's new model, with improved performance, longer responses, and access via the API and a public-facing beta website, claude.ai (published 11 July 2023).
- Reports that users can input up to 100K tokens in each prompt, and that Claude 2 writes longer documents, from memos to letters to stories up to a few thousand tokens, in one go.
- Reports benchmark results against Claude 1.3: 76.5% on the multiple choice section of the Bar exam (up from 73.0%), above the 90th percentile on the GRE reading and writing exams, 71.2% on Codex HumanEval (up from 56.0%), and 88.0% on GSM8k (up from 85.2%).
- Reports that on an internal red-teaming evaluation Claude 2 was 2x better at giving harmless responses compared to Claude 1.3, and that Anthropic used a variety of safety techniques and extensive red-teaming to improve its outputs.
- Says the model is generally available in the US and UK, that the API for businesses is offered at the same price as Claude 1.3, and that the chat experience is an open beta.

## Limits

The announcement gives no parameter count, architecture, layer or head counts, vocabulary size, number of pretraining tokens, optimizer, schedule, batch size or precision, and publishes no configuration file. It says nothing about weights or a licence. It says nothing about the training data beyond a partner's statement that Claude 2 was trained on more recent data.