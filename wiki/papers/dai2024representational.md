---
type: paper
title: "Representational Analysis of Binding in Language Models"
authors: [Qin Dai, Benjamin Heinzerling, Kentaro Inui]
year: 2024
venue: "Conference on Empirical Methods in Natural Language Processing (EMNLP) 2024"
arxiv: "2409.05448"
doi: "10.18653/v1/2024.emnlp-main.967"
summary: Localizes a low-rank ordering ID subspace in language-model entity activations and shows that editing along its principal direction changes which attribute the model binds to an entity.
aliases: ["Dai et al. 2024"]
review: draft
---

## What it shows

- Studies in-context entity binding on an entity tracking dataset of seven entity-attribute pairs, with Llama2-7B as the main model (Section 4.2).
- Uses PCA on entity activations to find a low-rank subspace, called the ordering ID (OI) subspace, whose first principal component (OI-PC) orders entities by their left-to-right ordering index, most visibly in middle layers (Sections 2 and 3).
- Reports that intervening along the OI-PC by adding a step shifts the model's prediction for an entity to the attribute at the corresponding ordering index, as measured by logit difference and logit flip across six relation datasets on Llama2-7B (Sections 4.3 and 4.4, Figures 3 to 5).
- Reports that the OI-PC correlates with ordering index but not with token position, using datasets that equalize or shift positional information with pseudo relations and filler words (Section 4.5, Figures 6 and 7).
- Reports that the OI-PC distance is lower between related entity-attribute pairs than between arbitrary pairs, while the subspace retains a strong correlation with ordering even when relations are removed, so it mainly encodes ordering rather than the relation (Sections 4.6 and 4.7).
- Reports the pattern across Llama2-7B, Llama3-8B, Qwen1.5-7B, Pythia-6.9B and the fine-tuned Float-7B (Sections 1 and 4.3-4.4, Appendices A.5, A.6, A.9 and A.10).

## Limits

The analysis is empirical and on synthetic entity-tracking datasets, not natural text; the paper says it lacks a theoretical account of why PCA captures the ordering subspace. It studies attribute prediction only, not inferring an entity from an attribute; it analyzes query activations rather than context activations; and it infers the change in binding ID from the output rather than observing the interaction between ordering and binding directly. It localizes a subspace and demonstrates a causal effect, but does not identify the circuit that produces or uses it.
