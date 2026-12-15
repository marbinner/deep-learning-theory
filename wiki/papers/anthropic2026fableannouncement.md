---
type: paper
title: "Introducing Claude Fable 5.1 and Claude Mythos 5.1"
authors: [Anthropic]
year: 2026
venue: "Anthropic"
url: "https://www.anthropic.com/claude-fable-and-mythos-5-1"
aliases: ["Anthropic Fable 5.1 announcement"]
summary: "Anthropic's announcement of Claude Fable 5.1 and Claude Mythos 5.1: the same model with different levels of safeguards, lower cache-read pricing, stronger safeguards and mechanisms that make distillation attacks harder."
review: draft
---

## What it shows

- Says that Claude Fable 5.1 and Claude Mythos 5.1 are the same model with different levels of safeguards: Fable 5.1 is generally available, and Mythos 5.1 is available only through Anthropic's trusted access programs, with safeguards designed to support work in cybersecurity and the life sciences (Introduction).
- Says that Fable 5.1 costs an estimated 25% less than Fable 5 for typical workloads wherever usage is billed by token, because the price of cache reads is reduced, with savings up to approximately 45% for highly agentic work; cache reads now cost $0.25 per million tokens, and the rest of the pricing is the same as Fable 5's, $10 per million input tokens and $50 per million output tokens (Price paragraph and Cost and availability).
- Reports that the new biology safeguards fire 85% less often for benign requests related to elementary biology and medical questions than those that launched with Fable 5, and that the updated cybersecurity safeguards produce an average of around 60% fewer interventions per session relative to the previous safeguards (More precise safeguards for biology and cybersecurity).
- Says that Fable 5.1 comes with strengthened mechanisms that make distillation attacks harder: new API accounts can no longer manually edit Claude's prior context in a multi-turn conversation while preserving the transcript of Claude's prior thinking, which closes off a publicly documented distillation technique (Anti-distillation mechanisms).

## Limits

The announcement is a product announcement, not a technical report: it gives no parameter count, architecture, training tokens, optimizer or training procedure, and publishes no configuration file. Its anti-distillation mechanisms are measures against distillation of Fable 5.1; the page says nothing about any model whose outputs trained Fable 5.1.
