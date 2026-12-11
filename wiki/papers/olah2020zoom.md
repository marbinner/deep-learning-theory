---
type: paper
aliases: [olahzoom]
title: "Zoom In: An Introduction to Circuits"
authors: [Christopher Olah, Nick Cammarata, Ludwig Schubert, Gabriel Goh, Michael Petrov, Shan Carter]
year: 2020
venue: "Distill, volume 5, issue 3, article e00024.001"
doi: 10.23915/distill.00024.001
url: https://distill.pub/2020/circuits/zoom-in
summary: Argues that features are the unit of analysis of a trained network, that they are wired into circuits, and that analogous features and circuits form across models and tasks.
review: draft
---

## What it shows

- States three claims about neural networks: that features — directions in activation space that represent properties of the input — are the fundamental unit of analysis; that features are connected into circuits by the weights; and that analogous features and circuits form across models and tasks (the claims are stated together at the top of the article and again in its glossary).
- Calls all three claims deliberately speculative, and says that the third has been suggested before: prior work shows that different networks develop highly correlated neurons and similar hidden-layer representations.
- Offers the article's own evidence for the third claim as anecdotal: a couple of low-level features, such as curve detectors and high-low frequency detectors, seem to form across AlexNet, InceptionV1, InceptionV3 and residual networks, and in models trained on Places365 instead of ImageNet (the section "Claim 3: Universality").
- Defines a universal feature as one that reliably forms across different models and tasks, in the glossary.
- Says that these observations leave it open whether the universality of some low-level vision features is the exception or the rule.

## Limits

The evidence for universality is described by the authors as anecdotal, drawn from a few low-level features of vision models; the article gives no count of how many features recur, no measure of the agreement between models, and no test on a second architecture family beyond convolutional vision networks. The rest of the article works with InceptionV1 alone.