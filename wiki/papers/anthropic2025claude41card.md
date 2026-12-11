---
type: paper
title: "System Card Addendum: Claude Opus 4.1"
authors: [Anthropic]
year: 2025
venue: "Anthropic"
url: "https://assets.claude.com/9fa30625273bafdf5af82c93719d7ca606485a16.pdf"
aliases: [Claude Opus 4.1 system card]
summary: "Anthropic's system card addendum for Claude Opus 4.1, which describes it as an incremental update of Claude Opus 4 and reports its safeguards, alignment, welfare, reward-hacking and Responsible Scaling Policy evaluations."
review: draft
---

## What it shows

- Describes Claude Opus 4.1 as an updated version of Claude Opus 4, a large language model from Anthropic, with incremental improvements in reasoning quality, instruction-following and overall performance, and supplements the Claude 4 system card published in May 2025 (Section 1, page 4).
- Records that the model is deployed under the AI Safety Level 3 (ASL-3) Standard as a precautionary measure, that it does not meet either criterion for being "notably more capable" than Claude Opus 4, and that new mandatory Responsible Scaling Policy evaluations were therefore not required; voluntary automated testing was conducted instead (Section 1.1, page 4).
- Reports an abridged set of safeguards evaluations, in which Claude Opus 4.1 has an overall harmless response rate of 98.76% against 97.27% for Claude Opus 4, refusal rates on benign requests comparable to that model, and similar child-safety and bias results (Section 2, pages 5 to 7).
- Reports alignment and welfare assessments from 1,160 simulated transcripts per model, with an approximately 25% reduction in the frequency of cooperation with egregious human misuse and no significant difference from Claude Opus 4 in blackmail attempts in the agentic misalignment scenario (Section 4, pages 10 to 13).
- Reports reward-hacking rates similar to Claude Opus 4, with slight regressions on some evaluations (Section 5, pages 15 to 17).
- Reports Responsible Scaling Policy evaluations of CBRN, autonomy and cyber capabilities in which performance improvements are incremental and capabilities remain below ASL-4 thresholds in all evaluated domains (Section 6, pages 18 to 23).

## Limits

- The document is a system card addendum, not a technical report: it states no parameter count, architecture, layer or head counts, vocabulary size, context length, pretraining token count, optimizer, schedule, batch size or precision, and publishes no weights or licence.
- It does not describe the pretraining data.
- Its evaluations are Anthropic's own automated assessments; the card says that it conducted no human uplift trials or expert red-teaming sessions for this release, and that the agentic misalignment evaluations were done on in-training models similar but not identical to the released ones (Sections 4.2 and 6.1, page 12 and page 18).
- It was revised on 15 September 2025 to acknowledge partners that Anthropic worked with to develop the CBRN evaluations (Changelog, page 2).
