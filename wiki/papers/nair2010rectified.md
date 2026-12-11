---
type: paper
title: "Rectified Linear Units Improve Restricted Boltzmann Machines"
authors: [Vinod Nair, Geoffrey E. Hinton]
year: 2010
venue: "Proceedings of the 27th International Conference on Machine Learning (ICML 2010)"
url: "https://www.cs.toronto.edu/~hinton/absps/reluICML.pdf"
summary: Introduces noisy rectified linear units for restricted Boltzmann machines, uses their deterministic version, which computes the positive part of its input, and reports that they learn features better than binary hidden units.
aliases: [nair-hinton-2010]
review: draft
---

## What it shows

- Replacing each binary hidden unit of a restricted Boltzmann machine by an infinite number of copies with the same weights and progressively more negative biases gives a "stepped sigmoid unit", and its activity is approximated by a noisy rectified linear unit whose sampled value is `max(0, x + N(0, sigma(x)))`, where `N(0, V)` is Gaussian noise with zero mean and variance `V` (Section 2).
- The discriminative models in the paper use the deterministic version of these units, which computes `y = max(0, x)`, with the gradient taken as `0` when `x <= 0` and `1` when `x > 0` (Section 4).
- On the jittered-cluttered NORB dataset the rectified units give better discriminative performance than binary hidden units (Section 5). On face verification on Labeled Faces in the Wild the models using them seem to be more accurate, but the paper says the standard deviations are too large to draw firm conclusions (Section 6.3).

## Limits

- The experiments are on restricted Boltzmann machines, their discriminatively fine-tuned versions, and classifiers of one or two hidden layers trained from random initialization; they are not on networks deeper than two hidden layers trained from random initialization.