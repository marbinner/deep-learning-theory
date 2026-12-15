---
type: paper
title: "Introducing Claude Fable 5.1 and Claude Mythos 5.1"
authors: [Anthropic]
year: 2026
venue: "Anthropic"
url: "https://www.anthropic.com/claude-fable-and-mythos-5-1"
aliases: ["Fable 5.1 launch announcement"]
summary: "Anthropic's announcement of September 2026 releasing Claude Fable 5.1 and Claude Mythos 5.1: the coding and knowledge-work results, the scientific-research examples, the improved safeguards, the trusted access programs, and the pricing."
review: draft
---

The announcement is published on Anthropic's site in September 2026 and is not on arXiv; the page is readable by the tool, so the passages quoted in the wiki were copied from it. The title of this note names the announcement; the two models it introduces have pages of their own, [[Claude Fable 5.1]] and [[Claude Mythos 5.1]].

## What it shows

- Introduces Claude Fable 5.1 and Claude Mythos 5.1 as the same model with different levels of safeguards: Fable 5.1 is generally available, while Mythos 5.1 is available only through trusted access programs, with safeguards designed to support work in cybersecurity and the life sciences (Introduction).
- Reports that Fable 5.1 sets a new standard for coding, knowledge work and long-running problem-solving, with benchmark tables against Fable 5, Opus 5 and GPT-5.6 Sol, and quotes early-access partners on the gains (A new performance frontier).
- Reports scientific-research results: Mythos 5.1 designed very high-affinity protein binders with a hit rate reaching nearly 50% across 12 targets, Fable 5.1 trained a neural network for a new high-resolution elevation map of a third of Venus, and Mythos 5.1 sped up seven open-source deep learning models by up to 2.5 times with custom GPU kernels (Scientific research).
- Summarizes the safety work: Mythos 5.1's chemical and biological capabilities are greater than Mythos 5's but still fall short of the next risk tier of the Responsible Scaling Policy; it demonstrates the strongest cyber capabilities of any model Anthropic has released, within the lower category of the Frontier Compliance Framework; no critical-severity jailbreak of the safeguards was found; and the automated behavioral audit found Mythos 5.1 better aligned across most metrics than Mythos 5 (Safety, security, and alignment).
- Describes the trusted access programs for Mythos 5.1: the Cyber Verification Program and the Life Sciences Verification Program, the latter developed in partnership with the US government with its first participants enrolled; Claude Security is now also powered by Claude Mythos 5.1 (Trusted access for Claude Mythos 5.1).
- Reports the pricing and availability: Fable 5.1 is available on all platforms with `claude-fable-5-1` on the Claude API, priced at $10 per million input tokens and $50 per million output tokens, with cache reads reduced by 75% to $0.25 per million tokens, cutting typical-workload costs by around 25% and highly agentic workloads by up to around 45% relative to Fable 5 (Cost and availability).
- Reports compliance with the EU AI Act's Code of Practice on Transparency of AI-Generated Content: a watermark on the outputs of models released after 2 August 2026 and a detection API in private preview (Compliance with the EU AI Act).

## Limits

The announcement is a product page, not a technical report: it states no parameter count, no architecture, no training data or tokens, no optimizer or schedule, and no context window. The benchmark and red-teaming figures are Anthropic's own or its partners', and the page carries no day of its own beyond the month September 2026.