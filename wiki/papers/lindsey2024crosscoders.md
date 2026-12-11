---
type: paper
title: "Sparse Crosscoders for Cross-Layer Features and Model Diffing"
authors: [Jack Lindsey, Adly Templeton, Jonathan Marcus, Thomas Conerly, Joshua Batson, Christopher Olah]
year: 2024
venue: "Transformer Circuits Thread"
url: "https://transformer-circuits.pub/2024/crosscoders/index.html"
summary: Introduces sparse crosscoders, which read from and write to several layers or models at once, and reports preliminary experiments on cross-layer features and on diffing a base model against its finetuned version.
aliases: ["Lindsey et al. 2024"]
review: draft
---

## What it shows

- Defines a crosscoder: a sparse dictionary whose encoder reads the activations of several layers, or several models, and whose decoders reconstruct each of them, with a reconstruction loss summed over the layers and a sparsity penalty weighted by the sum over layers of each feature's decoder norm (Section 2). Autoencoders and transcoders are special cases.
- Trains a global, acausal crosscoder on the residual stream of all 18 layers of a model and compares it with 18 per-layer sparse autoencoders: controlling for the total number of features, the crosscoder has a lower evaluation loss, and it gives a less redundant decomposition of the whole model's activations, at a cost of about twice the training compute at large budgets (Section 3.1).
- Reports that most crosscoder features peak in one layer and decay around it, and that their decoder directions are much more stable across layers than chance would give, though they still drift substantially across layers (Section 3.2).
- Trains a one-million-feature crosscoder on the middle layer of Claude 3 Sonnet and the base model it was finetuned from, and finds that features cluster into base-specific, finetune-specific and shared groups, with four to five thousand model-specific features for each model (Section 4.3).

## Limits

The note calls itself a research update, not a full paper, and its experiments are preliminary. It does not systematically evaluate the interpretability of crosscoder features (Section 3.2). It does not report the corpus, the optimizer or the initialization of the dictionaries in its cross-layer experiment (Section 3.1). In the model diffing experiment most of the model-specific features are not immediately interpretable, and the examples given are cherry-picked (Section 4.3). It warns that a crosscoder's causal graph may differ from the mechanism the model uses (Section 5.2).
