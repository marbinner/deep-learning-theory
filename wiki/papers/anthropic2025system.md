---
type: paper
title: "System Card: Claude Sonnet 4.5"
authors: [Anthropic]
year: 2025
venue: Anthropic
url: https://assets.claude.com/963373e433e489a87a10c823c52a0a013e9172dd.pdf
aliases: ["Anthropic 2025 system card"]
summary: Anthropic's system card for Claude Sonnet 4.5, which describes the model's training data and extended thinking mode and reports its safeguards, alignment, cyber, CBRN and AI research evaluations.
review: draft
---

## What it shows

- Describes Claude Sonnet 4.5 as a hybrid reasoning large language model from Anthropic with strengths in coding, agentic tasks and computer use, and records that it was deployed under the AI Safety Level 3 standard (Abstract; Section 1.2.4).
- Says that the model was trained on a proprietary mix of publicly available information on the Internet as of July 2025, non-public data from third parties, data from data-labeling services and paid contractors, data from Claude users who opted in, and data generated internally, and that it was then post-trained with reinforcement learning from human feedback and from AI feedback (Section 1.1.1).
- Describes the toggle between a default mode of fast responses and an extended thinking mode in which the model writes out a chain of thought, summarized by a smaller model when it grows very long (Section 1.1.2).
- Reports evaluations of safeguards and harmlessness, honesty, agentic safety, cyber capabilities, reward hacking, alignment, model welfare, and the CBRN and autonomous AI research and development risks named by Anthropic's Responsible Scaling Policy, including white-box interpretability investigations of the model's internal representations (Sections 2 to 9).

## Limits

The card is a safety evaluation, not a technical report: it states no parameter count, layer count, width, training-token count or optimizer, and gives no proportions for its training data; it states no architecture beyond calling the model a large language model. The only context window it names is the 200k tokens of one agentic evaluation, and the card does not say whether that is a limit of the model. Most of the evaluations are Anthropic's own, run on its own snapshots and scaffolds, but the card says that in a few cases evaluations were performed by third parties who had access to the model prior to release, and that it shared late pre-deployment snapshots with the UK AI Security Institute and Apollo Research (Section 7.3); Gray Swan, an external red-teaming partner, ran its Agent Red Teaming benchmark against 23 models from Anthropic and other developers (Section 4.2.1). It also says that it cannot clearly rule out the ASL-3 risks, so it deploys the model under ASL-3 as a precautionary measure (Section 1.2.4).
