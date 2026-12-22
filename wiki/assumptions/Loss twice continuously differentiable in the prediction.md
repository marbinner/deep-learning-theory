---
type: assumption
summary: The loss of a single prediction has two continuous derivatives with respect to the prediction, so that gradient flow has a unique path wherever the network is smooth.
axis: objective
implies: ["[[Loss continuously differentiable in the prediction]]"]
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Gradient flow]]"]
review: draft
---

The loss $\ell(\hat y, y)$ of a prediction $\hat y$ and a label $y$ is twice continuously differentiable in the prediction.

## Remarks

- The [[Cross-entropy loss|cross-entropy loss]] of the scores and the [[Squared loss|squared loss]] satisfy it. The hinge loss does not.
- The condition is on the loss as a function of the prediction. The objective as a function of the parameters has two continuous derivatives only where the network has them too.
