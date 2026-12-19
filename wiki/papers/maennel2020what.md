---
type: paper
title: "What Do Neural Networks Learn When Trained With Random Labels?"
authors: [Hartmut Maennel, Ibrahim Alabdulmohsin, Ilya Tolstikhin, Robert J. N. Baldock, Olivier Bousquet, Sylvain Gelly, Daniel Keysers]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2006.10455"
summary: Proves that with Gaussian inputs and an orthogonally invariant initialization the distribution of first-layer weights after training on random labels has covariance aligned with the input covariance, and studies the transfer implications.
review: draft
---

## What it shows

- Proves that, with Gaussian inputs, an orthogonally invariant initialization and labels drawn independently of the inputs, the covariance of the first-layer weights after training on random labels is aligned with the input covariance. See [[First-layer weights trained on random labels align with the input covariance]].
- Reports measurements of the misalignment between the covariance of the first-layer filters and the input patch covariance in a two-layer convolutional network on CIFAR-10, and shows that it is also small when training on real labels.
- Shows experimentally that pre-training on random labels can accelerate training on a disjoint downstream dataset even after rescaling the weights to their initial norm, and that in some settings the effect is negative, which the source attributes — as "likely" — to specialization at the later layers, which exacerbates the inactive ReLU phenomenon.
- Decomposes the effect into a one-dimensional transfer function that maps each eigenvalue of the input covariance to the corresponding eigenvalue of the weight covariance, and reports its shape empirically.

## Limits

The proposition concerns the distribution of first-layer weights over training runs, not the weights of a single finite run, and it assumes Gaussian inputs or non-overlapping convolutional patches. The transfer experiments are empirical and the shape of the transfer function is not derived.