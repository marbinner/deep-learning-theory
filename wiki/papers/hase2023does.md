---
type: paper
title: "Does Localization Inform Editing? Surprising Differences in Causality-Based Localization vs. Knowledge Editing in Language Models"
authors: [Peter Hase, Mohit Bansal, Been Kim, Asma Ghandeharioun]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2301.04213"
summary: Finds that causal-tracing localization of a fact in GPT-J is essentially uncorrelated with the success of editing that fact, and that the choice of edit layer explains almost all of the variance instead.
review: draft
---

## What it shows

- Repeats causal tracing on GPT-J with the CounterFact dataset, on 652 facts that the model completes correctly, and measures the rewrite score of ROME at layers 1, 5, 6, 9, 13, 17, 21, 25 and 28.
- Finds a slightly negative correlation between the tracing effect at a layer and ROME's rewrite score there, minus 0.13 with a p-value below 0.001, and a near-zero correlation in most layers.
- Fits linear regressions of rewrite score on the tracing effect, on the edit layer, and on both: the edit layer alone explains 94.7% of the variance, while adding the tracing effect raises this to 94.8%, so tracing explains 0.1% once the layer is known.
- Introduces four variants of the editing problem (Tracing Reversal, Fact Erasure, Fact Amplification and Fact Forcing); across ROME, MEMIT and constrained fine-tuning, tracing effects add at most 3.2% of explained variance over the edit layer, whose R-squared averages 58.5%.
- Concludes that causal tracing answers where factual information is carried in the forward pass, which is a different question from where to intervene to change what the model expresses.

## Limits

The experiments use GPT-J (6B) and GPT-2 XL, the CounterFact and zsRE datasets, and layer-level causal tracing and MLP editing methods. The paper says the conclusions may not extend to larger models, other forms of knowledge, or other localization and editing methods. It does not claim that factual recall is not localized; it claims that localization does not predict editing success.
