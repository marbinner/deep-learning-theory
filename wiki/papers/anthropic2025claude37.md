---
type: paper
title: "Claude 3.7 Sonnet System Card"
authors: [Anthropic]
year: 2025
venue: "Anthropic"
url: "https://www.anthropic.com/claude-3-7-sonnet-system-card"
aliases: [Claude 3.7 Sonnet System Card]
summary: Anthropic's system card for Claude 3.7 Sonnet, describing it as a hybrid reasoning model, its training data and process, its extended thinking mode, and the safety evaluations behind its release.
review: draft
---

## What it shows

- Claude 3.7 Sonnet is a hybrid reasoning model in the Claude 3 family, with a standard mode and an extended thinking mode that users toggle on or off; the mode is set by a system prompt that fixes the maximum number of thinking tokens, and extended thinking was learned by reinforcement learning (Sections 1 and 1.2).
- The pretraining data is a proprietary mix of publicly available information on the internet, non-public third-party data, data from labeling services and paid contractors, and data generated internally; the model was trained on public internet data through November 2024 and has a knowledge cutoff at the end of October 2024 (Section 1.1).
- The model was trained with human feedback techniques and with Constitutional AI, which specifies rules and principles for reinforcement learning, and some of the human feedback data used to finetune Claude was made public with Anthropic's RLHF research (Section 1.1).
- The card reports the Responsible Scaling Policy evaluations behind the ASL-2 release decision, including CBRN and autonomy evaluations, computer-use prompt-injection tests, and studies of the faithfulness of extended thinking (Sections 4 to 7).

## Limits

- The card does not disclose the parameter count, the architecture, the number of layers or attention heads, the vocabulary size, the context window, the number of pretraining tokens, the optimizer or the learning-rate schedule.
- It does not say how the extended thinking mode is trained beyond saying that reinforcement learning is used, and it gives no reward or data for that stage.
- The safety evaluations are Anthropic's own and, for several domains, use automated graders and internal harnesses that the card describes rather than publishes in full.