---
type: paper
title: "What Does the Weight Norm Control in Grokking? Logit-Scale Mediation under Cross-Entropy"
authors: [Truong Xuan Khanh]
year: 2026
venue: "arXiv preprint"
arxiv: "2606.18465"
summary: Separates the weight norm from the scale of the logits with a fixed output temperature, and finds that under cross-entropy the norm acts on the grokking delay mostly through the logits.
review: draft
---

## What it shows

- Holds the weight norm of a two-layer MLP at chosen multiples of its norm at grokking and finds, at five moduli, a grokking time that grows exponentially with the held norm (Section 3, Table 1).
- Divides the logits by a fixed temperature at a held norm. Under the cross-entropy loss this moves the grokking time over the whole range that raising the norm produces, and over a grid of norms and temperatures the time follows the scale of the logits: [[At a fixed weight norm an output temperature moves the grokking delay as far as the norm does under cross-entropy]] (Sections 4.1, 4.2 and 4.4, Tables 2 and 3).
- Repeats the test with the squared error, where the target fixes the scale of the logits: [[Under the squared loss the weight norm moves the grokking time about half as much and not through the logit scale]] (Section 4.3).
- Starts four runs from one saved state after memorisation. The grokking time follows the value at which the norm is held and not the operation of rescaling (Section 4.6).
- Repeats two runs in double precision. At 1.15 times the norm at grokking nothing changes. At 1.25 times that norm the single-precision run shows softmax collapse and generalizes, and the double-precision run does not generalize within 60,000 steps (Section 5, Table 4).

## Limits

The paper confines its claims to weight decay on modular arithmetic. The numbers are for MLPs at two moduli; a transformer without layer normalization shows an effect in the same direction, with noisier logits and no estimate of the recovered share (Sections 4.5 and 7). The scale of the logits is read at the grokking step, so it is itself an outcome, and the paper rests the causal claim on the temperature runs and not on the collapse. The route by which the norm acts under the squared error is not identified. The confidence intervals cover the variation over seeds and not the interpolation on the axis of the logit scale.
