---
type: paper
title: "What Makes for Good Views for Contrastive Learning?"
authors: ["Yonglong Tian", "Chen Sun", "Ben Poole", "Dilip Krishnan", "Cordelia Schmid", "Phillip Isola"]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2005.10243"
summary: "Argues through information theory and experiments that contrastive views should share the minimal information needed for the downstream task, and tests this InfoMin principle on spatial, color and augmentation views."
review: draft
---

## What it shows

- Defines a sufficient encoder, a minimal sufficient encoder and the optimal representation of a task as the minimal sufficient statistic of the input with respect to the task label (Definitions 1–3, Section 3.1).
- Identifies three regimes in the relationship between the information shared by two views and the task label: missing information when $\mathrm{I}(v_1;v_2) < \mathrm{I}(x;y)$, a sweet spot where the shared information coincides with the task information, and excess noise when more than the task information is shared (Section 3.2, Figure 1b).
- Proposition 3.1 states the InfoMin principle: for minimal sufficient encoders, the views optimal for a task minimize $\mathrm{I}(v_1;v_2)$ subject to retaining the task information $\mathrm{I}(v_1;y)=\mathrm{I}(v_2;y)=\mathrm{I}(x;y)$, and the resulting representation is optimal for the task.
- Empirically, reducing mutual information between views by spatial distance, color-space splitting or stronger augmentation produces a reverse-U relationship with downstream accuracy over a range of settings, and InfoMin Aug combined with the JigSaw strategy reaches 73.0% top-1 on ImageNet linear readout with a ResNet-50 (Sections 3.3–4).

## Limits

- Proposition 3.1 assumes minimal sufficient encoders and views that already retain all task information; it is a characterization of the optimal views, not a guarantee for a particular encoder or finite sample.
- The empirical relation between mutual information and accuracy is measured with an InfoNCE proxy and varies with architecture; the authors state that the shared information cannot be controlled without knowing the downstream task.
- The analysis is information-theoretic and does not predict which features a finite network will actually discard under a given augmentation distribution.

> [!notation]
> - $v$ — a view of the input; $v_1,v_2$ are the two views.
> - $\mathrm{I}$ — the mutual information between two random variables.
