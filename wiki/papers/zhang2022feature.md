---
type: paper
title: "Feature Forgetting in Continual Representation Learning"
authors: ["Xiao Zhang", "Dejing Dou", "Ji Wu"]
year: 2022
arxiv: "2205.13359"
summary: Builds a synthetic task set with interpretable shared features, visualizes their corruption when temporarily absent from a task, and proposes gating adapters that reduce feature forgetting.
review: draft
---

## What it shows

- **Protocol for representation learning.** The paper evaluates continual representations by transfer to held-out tasks across a range of training sizes and observes a gap to multi-task training that grows with the number of tasks (Section 3.1–3.3, Figure 2).
- **Feature forgetting in synthetic tasks.** With a four-layer ReLU multilayer perceptron trained on synthetic regression tasks whose shared linear feature alternates between two features, similarity of learned first-layer weights to the ground-truth feature rises when that feature is present and falls when it is absent; the similarity plateaus around 0.8 (Section 4.1–4.2, Figure 4).
- **Adapters mitigate it.** Gating adapters that select features reduce feature forgetting and improve representation quality on synthetic tasks and on image benchmarks such as Split-TinyImageNet, Split-CIFAR100 and Stream-51 (Section 5, Figures 5–7).

## Limits

- The synthetic analysis is restricted to a controlled regression task with linear shared features and a small number of alternating feature sets; the paper also reports more settings in Appendix C.2 (Section 4.2, Appendix C.2).
- On real datasets, adapters cover only part of the gap to multi-task learning, and feature forgetting is one of several factors proposed to explain the deficiency of continual representation learning (Sections 3.3 and 5.3).
- The paper notes that starting from a pretrained representation and extending to other modalities and transformer models are left to future work (Limitations).
