---
type: paper
title: "Do LLMs Really Know What They Don't Know? Internal States Mainly Reflect Knowledge Recall Rather Than Truthfulness"
authors: [Chi Seng Cheang, Hou Pong Chan, Wenxuan Zhang, Yang Deng]
year: 2026
venue: "Findings of the Association for Computational Linguistics: ACL 2026"
arxiv: "2510.09033"
doi: "10.18653/v1/2026.findings-acl.34"
summary: Splits factual queries into factual associations, associated hallucinations and unassociated hallucinations by a causal attention intervention, and finds hidden states separate the last two but not the first.
aliases: ["Cheang et al. 2026"]
review: draft
---

## What it shows

- Builds a cloze-query dataset from Wikidata triples on LLaMA-3-8B and Mistral-7B-v0.3, and labels each generation factual association (FA), associated hallucination (AH — non-factual content produced through input-triggered parametric associations) or unassociated hallucination (UH — non-factual content without reliance on parametric associations), by blocking attention from subject tokens and thresholding the Jensen-Shannon divergence of the output distribution against the average over correct answers (Sections 3.1 to 3.3; 12,293 queries per model, 1,406 AH and 7,381 UH on LLaMA-3-8B).
- Reports by causal intervention on all three stages of factual recall that AHs and FAs share highly similar information flows — subject enrichment, subject-to-last attention, decoding — while UHs show substantially weaker flow, so hidden states primarily capture whether the model recalls parametric knowledge rather than whether the output is correct (Section 4.1).
- Reports that subject-representation norms of AHs match FAs while UHs are weaker, that FAs and AHs concentrate on high-popularity subjects while UHs dominate low-popularity ones, and that last-token representations of UHs cluster apart from FAs while AHs overlap them (Sections 4.2, 4.4).
- Reports that white-box probes separate UHs from FAs at AUROC 0.91 to 0.93 on LLaMA-3-8B (0.81 to 0.92 on Mistral-7B-v0.3) but AHs from FAs only at 0.58 to 0.69 on LLaMA-3-8B and 0.57 to 0.63 on Mistral-7B-v0.3, and that black-box signals (answer probability, subject popularity) sit near chance on AHs (0.48 to 0.49 on LLaMA-3-8B, 0.46 to 0.52 on Mistral-7B-v0.3), reading this as internal probes and black-box methods alike capturing knowledge reliance rather than truthfulness (Section 5, Table 2).
- Reports that refusal tuning generalizes on UHs (refusal ratio 82% on LLaMA) but not on AHs (33%), because AH representations are too geometrically diverse for a consistent refusal pattern (Section 6).

## Limits

The AH/UH split depends on the paper's own intervention and threshold, and the paper notes the strong attention-flow effect for AHs and FAs is expected since the labeling uses attention masking, with subject and last-token interventions as independent checks. The setting is factual completion prompts on two 7B to 8B open models; the paper says it does not extend to long-form or open-ended generation, does not include verbalization-based detection, and is limited to open-source models. It measures nothing about rephrased questions, and its conclusion is about what internal states do not separate, not about correcting wrong answers.