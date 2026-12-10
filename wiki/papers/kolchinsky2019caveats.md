---
type: paper
title: "Caveats for information bottleneck in deterministic scenarios"
authors: [Artemy Kolchinsky, Brendan D. Tracey, Steven Van Kuyk]
year: 2019
venue: "International Conference on Learning Representations (ICLR)"
arxiv: "1808.07593"
summary: "Shows that when the label is a deterministic function of the input, the information bottleneck curve has trivial optima at every point and a classifier with zero error cannot trade prediction for compression across layers."
review: draft
---

## What it shows

- When the label is a deterministic function of the input, the information bottleneck curve is piecewise linear and saturates the data processing inequality, so it cannot be explored by maximizing the information bottleneck Lagrangian over its trade-off parameter (Sections 3 and 4).
- Every point on the increasing part of the curve is achieved by a mixture of a constant representation and an exact copy of the label, so an information-bottleneck-optimal representation need not be a useful compression of the input (Section 5).
- A multi-layer classifier that classifies every training input correctly cannot show a strict trade-off between compression and prediction across its layers: all its layers carry the same information about the label, and they can differ only in how much information about the input they retain (Section 6).
- Shows on MNIST that the Lagrangian recovers only three points of the curve, that the optimal representations found are not meaningful clusterings, and that the layers of a zero-error classifier lie on the flat part of the curve (Section 7).

## Limits

- The results concern global optima of the information bottleneck problem; the paper says they do not address practical optimization or the estimation of mutual information (Section 1).
- The third result assumes that the classifier has zero probability of error, which the paper says occurs when the label is a deterministic function of the input but need not occur otherwise (Section 6).