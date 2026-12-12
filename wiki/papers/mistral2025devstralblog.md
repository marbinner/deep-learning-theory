---
type: paper
title: "Devstral | Mistral AI"
authors: ["Mistral"]
year: 2025
venue: "Mistral AI blog"
url: https://mistral.ai/news/devstral/
aliases: ["Devstral announcement"]
summary: "Mistral AI's announcement of Devstral, dated 21 May 2025: its agentic LLM for software engineering tasks, built with All Hands AI, released under the Apache 2.0 licence."
review: draft
---

## What it shows

- Devstral is announced on 21 May 2025 as Mistral AI's agentic LLM for software engineering tasks, built under a collaboration between Mistral AI and All Hands AI, and released under the Apache 2.0 license (opening paragraph).
- It is trained to solve real GitHub issues and runs over code agent scaffolds such as OpenHands or SWE-Agent; the announcement reports a score of 46.8% on SWE-bench Verified, outperforming prior open-source state-of-the-art models by more than 6 points (Agentic LLMs for software development).
- It is light enough to run on a single RTX 4090 or a Mac with 32GB RAM, and is served on the Mistral API under the name devstral-small-2505 at the same price as Mistral Small 3.1 (Versatile; Availability).
- The announcement calls it a research preview and says a larger agentic coding model is coming (What's next).

## Limits

- The announcement gives no number of parameters, no architecture, no number of layers, width, heads or feed-forward width, no context length, no vocabulary, no training data, no number of training tokens and no optimization settings; those are read from the technical report and the configuration of the released weights.
- It does not describe the post-training recipe beyond saying that the model is trained to solve real GitHub issues.
