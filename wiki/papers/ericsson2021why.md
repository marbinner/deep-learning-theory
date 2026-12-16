---
type: paper
title: "Why Do Self-Supervised Models Transfer? Investigating the Impact of Invariance on Downstream Tasks"
authors: ["Linus Ericsson", "Henry Gouk", "Timothy M. Hospedales"]
year: 2021
venue: "arXiv preprint arXiv:2111.11398"
arxiv: "2111.11398"
summary: "Measures the invariances learned by MoCo-v2 under spatial and appearance augmentations, shows they transfer to real-world pose and lighting changes, and finds that different downstream tasks benefit from opposite invariances."
review: draft
---

## What it shows

- Trains MoCo-v2 with ResNet-50 on ImageNet under default, spatial-only (crop/flip) and appearance-only (color jitter, grayscale, blur) augmentation schemes (Section 3).
- Measures feature invariance to synthetic and real-world transformations and finds that spatial augmentations induce spatial invariance (including to viewpoint) while appearance augmentations induce color and texture invariance (Sections 4.1–4.2, Tables 2–3).
- Evaluates linear readouts on downstream classification and spatially sensitive tasks, and finds that classification tasks prefer default or spatial augmentation while pose-related tasks (facial landmarks on 300W and pose estimation) benefit from appearance-style augmentation; on 300W the appearance model reaches 0.68$R^2$ against 0.47 for default and 0.17 for spatial (Section 5, Table 5).
- Shows that different self-supervised methods exhibit the same trade-off between spatial and appearance invariance (Appendix F, Figure F.1), and that concatenating representations with complementary invariances performs well across tasks (Section 5, Table 5).

## Limits

- The study compares one model family (MoCo-v2 with ResNet-50) and a fixed set of augmentation groups; the downstream tasks are frozen-feature linear probes.
- The invariance measurements and downstream evaluations measure correlation and performance, not a proof that a particular invariance makes a label unlearnable in all architectures.
- The paper does not derive a theory of which augmentations preserve which labels; it documents the empirical trade-off between learned invariances and downstream tasks.
