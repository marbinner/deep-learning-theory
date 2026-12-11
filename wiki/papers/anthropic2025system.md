---
type: paper
title: "System Card: Claude Opus 4.5"
authors: [Anthropic]
year: 2025
venue: "Anthropic"
url: "https://assets.claude.com/bf10f64990cfda0ba858290be7b8cc6317685f47.pdf"
summary: Anthropic's system card for Claude Opus 4.5, which states what the model was trained on and reports its capability and safety evaluations.
review: draft
---

The card is published on Anthropic's site at [anthropic.com/claude-opus-4-5-system-card](https://www.anthropic.com/claude-opus-4-5-system-card), which serves the PDF that this note cites as its `url`.

## What it shows

- States that Claude Opus 4.5 is a large language model from Anthropic, which the developer calls a frontier model whose capabilities are most prominent in software engineering and in tool and computer use (Abstract).
- States that the model was trained on a proprietary mix of publicly available information from the internet up to May 2025, non-public third-party data, data from data-labeling services and paid contractors, data from users who opted in, and data generated internally at Anthropic, and that after pretraining it underwent substantial post-training and fine-tuning involving a variety of techniques, including reinforcement learning from human feedback and reinforcement learning from AI feedback (Section 1.1.1).
- States that the model is a hybrid reasoning model, which can answer in a default mode or deliberate in an extended thinking mode, and that an effort parameter sets how extensively it reasons (Section 1.1.2).
- Reports the model's capability evaluations, among them SWE-bench Verified, Terminal-Bench, τ2-bench, OSWorld, ARC-AGI-1, MMMU and Vending-Bench 2, and its safeguards, honesty, agentic-safety, alignment and RSP evaluations, and records that it was released under the ASL-3 Standard (Abstract, Sections 2 to 7).

## Limits

The card is a system card for a model whose weights it does not publish: it discloses no parameter count, no layer, width or attention configuration, no pretraining corpus size, no optimizer or schedule of pretraining, and no licence. Every result in Table 2.3.A was run with a 200k-token context window and a 64k thinking budget unless a footnote says otherwise; the card does not state a single setting for every evaluation it reports. The longest context the card reports is 1,000,000 tokens, in the FinanceAgent evaluation (Section 2.13), with a 64k thinking budget; the card does not say that this is the model's maximum. The capability numbers are those the developer measured in-house, together with a few third-party assessments that the card labels; Table 2.3.A reports its results under one setting (200k context, 64k thinking budget, default effort and sampling), with exceptions noted in footnotes.