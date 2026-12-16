---
type: paper
title: "ZipIt! Merging Models from Different Tasks without Training"
authors: [George Stoica, Daniel Bolya, Jakob Bjorner, Pratik Ramesh, Taylor Hearn, Judy Hoffman]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2305.03053"
summary: Merges models trained on disjoint tasks by zipping correlated features within and across the two models, and reports that permuting one model to the other and averaging fails in that setting.
review: draft
---

## What it shows

- Reports that permuting one model to the space of the other and averaging them works for models trained on the same task but fails to account for the differences between models trained on disjoint tasks (Abstract and Section 3).
- Generalizes model merging to a "zip" operation that merges any correlated features, within one model as well as across the two, instead of only a one-to-one permutation between them (Section 4.1).
- Adds partial zipping, which merges the first layers and keeps the remaining layers of each model as separate heads, so that models with different output spaces can be merged (Section 4.2).
- On disjoint five-class halves of CIFAR-10 with ResNet-20 of width four times the standard, reports 79.1% joint accuracy for ZipIt against 58.4% for a permutation baseline and 87.4% for an ensemble, and reports the same pattern on CIFAR-100 and on disjoint 200-class halves of ImageNet with ResNet-50 (Section 5).
- Proves a bound for the two-layer random-initialization setting of Entezari et al. in which merging features within a model gives a lower loss increase than permutation alone when the model has redundant features (Appendix G).

## Limits

The method requires the two models to have the same architecture and, for full zipping, compatible output spaces; partial zipping leaves several heads and does not produce a single network. The CIFAR experiments use a CLIP-style loss rather than cross-entropy, and the paper reports that full zipping with cross-entropy performs worse. The gains depend on model width and capacity, and the theoretical result is for random initialization in a two-layer model, not for trained deep networks.
