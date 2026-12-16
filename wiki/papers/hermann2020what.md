---
type: paper
title: "What shapes feature representations? Exploring datasets, architectures, and training"
authors: [Katherine L. Hermann, Andrew K. Lampinen]
year: 2020
venue: "NeurIPS 2020"
arxiv: "2006.12433"
summary: "Finds in controlled vision and binary-feature experiments that models preferentially represent some predictive features, suppress others, and let an easier feature suppress a more predictive difficult one."
review: draft
---

## What it shows

- Reports that when two features redundantly and perfectly predict the label, models represent one more than the other; the preferred feature is the one more linearly decodable from an untrained model, and the other can be suppressed below its untrained decodability (Section 4.1, Figures 4 and A.7–A.8).
- Reports on the Binary Features dataset that a difficult XOR feature with fixed predictivity $0.9$ is used less and less as the predictivity of an easy linear feature rises, with the model switching to the easy feature before the two predictivities are equal; for example it prefers the easy feature at predictivity $0.8$ over the harder feature at $0.9$ (Section 4.3, Figure 6). See [[An easier feature can suppress a more predictive difficult feature]].
- Reports across AlexNet and ResNet-50 on shape, texture and color that task-irrelevant features are partially suppressed and task-relevant ones enhanced relative to an untrained model (Section 3.2), and that easier features dominate representational similarity across models and even in multi-task models (Section 5).

## Limits

- The evidence is empirical on synthetic images, a 32-bit binary feature dataset and a five-layer MLP; the paper gives no theorem explaining why one predictive feature suppresses another.
- Feature reliance is measured by decoding or by tests with the other feature made unpredictive, and the paper reports partial suppression rather than complete elimination in many settings; the source identifies "ease" with decodability from an untrained model or architecture-specific complexity.
