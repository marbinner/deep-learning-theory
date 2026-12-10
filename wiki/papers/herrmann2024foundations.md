---
type: paper
title: "On the Foundations of Shortcut Learning"
authors: [Katherine L. Hermann, Hossein Mobahi, Thomas Fel, Michael C. Mozer]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2310.16228"
summary: "Separates feature predictivity from availability, shows deep nonlinear models over-rely on the more available feature, and proves an availability bias for a one-hidden-layer ReLU network."
review: draft
---

## What it shows

- Defines feature predictivity and feature availability, and the shortcut bias as a model's reliance on the more available feature over that of the Bayes-optimal classifier. See [[Predictivity of a feature (definition)]], [[Availability of a feature (definition)]] and [[Shortcut bias (definition)]].
- On synthetic two-feature datasets, reports that models prefer the more available feature even when it is less predictive, that the bias grows with model depth, that nonlinear activations induce more bias than linear ones, and that nesting a feature behind a random network increases it. See [[A deeper and more nonlinear network over-relies on the more available feature]].
- Proves that in a linear network the sensitivity to the two features never distinguishes them, and that in a one-hidden-layer ReLU network in the kernel limit with small feature covariance it distinguishes them from the ninth derivative on, with the sign that favours the more available feature. See [[A linear network is unbiased to feature availability]] and [[A one-hidden-layer ReLU network is biased toward the more available feature]].
- Reports on synthetic images that ResNet-18 prefers the larger of a circle and a square even when the larger is less predictive, and on Waterbirds and CelebA that models trained to classify by a core feature rely on a non-core feature more than a Bayes-optimal classifier would, and that reducing the background's spatial extent, colour or spatial frequency reduces that reliance. See [[ResNet-18 prefers the object with the larger pixel footprint]].
- Hypothesizes that texture and image background are more available because of their large footprint, connecting the abstract framework to the shortcut examples of the literature.

## Limits

The theorems are about a two-layer network in the infinite-width, kernel limit with a quadratic approximation of the ReLU kernel, a small covariance matrix and a Laplace-type approximation of the integrals; they are not theorems about trained deep networks. The generative framework is a model of availability — amplification and nesting — not a measurement of it, and the reliance measure is defined through probes in the latent space of the framework. The naturalistic-dataset experiments are reported for ResNet-18 on Waterbirds and CelebA and for ImageNet-pretrained models in an appendix.