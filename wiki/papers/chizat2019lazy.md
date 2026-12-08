---
type: paper
title: "On Lazy Training in Differentiable Programming"
authors: [Lénaïc Chizat, Edouard Oyallon, Francis Bach]
year: 2019
venue: Advances in Neural Information Processing Systems 32 (NeurIPS 2019)
arxiv: "1812.07956"
summary: Shows that a large scaling factor makes a parametric model behave like its linearization at initialization, and contrasts this lazy regime with the critical scaling that gives the mean-field limit.
review: draft
---

## What it shows

- Defines lazy training as the regime in which the training path stays close to the path of the linearized model around initialization.
- Gives a criterion, the inverse relative scale of the model at initialization, under which the two paths remain close, and bounds their distance for gradient flows (Theorems 2.2 to 2.5).
- Shows that for a two-layer network with an output normalization that decays with the width, the expected inverse relative scale is small when the width times the normalization grows; a normalization that decays more slowly than one over the width is lazy.
- Identifies the critical normalization, one over the width, as the one that converges to the non-degenerate mean-field limit.
- Reports experiments on two-layer networks and deep convolutional networks in which lazy training does not identify the features and generalizes worse.

## Limits

The paper concerns gradient flows of a scaled objective and gives sufficient conditions for lazy training. Its experiments illustrate the difference between the regimes rather than establish it as a theorem for practical networks.