---
type: paper
title: "Bayes-optimal learning of an extensive-width neural network from quadratically many samples"
authors: [Antoine Maillard, Emanuele Troiani, Simon Martin, Florent Krzakala, Lenka Zdeborová]
year: 2024
venue: Advances in Neural Information Processing Systems 37 (NeurIPS 2024)
arxiv: "2408.03733"
doi: 10.52202/079017-2609
summary: Gives the Bayes-optimal estimation error, in the high-dimensional limit, for a one-hidden-layer teacher network with a quadratic activation seen from quadratically many samples, and exhibits a polynomial-time algorithm that reaches it.
review: draft
---

## What it shows

> [!notation]
> - $\alpha$ — the ratio of samples to the square of the input dimension, $n/d^2$.

- Computes the minimum mean square error of the Bayes-optimal estimator for a teacher that is a one-hidden-layer network with a quadratic activation, from $\alpha d^2$ Gaussian samples, in the limit where the input dimension and the width both grow to infinity with their ratio fixed, and where the sample count grows as $\alpha d^2$.
- Finds the sample complexity at which the estimation error reaches zero in the noiseless case, and relates it to a count of the degrees of freedom of the teacher.
- Gives a polynomial-time algorithm, GAMP with random-matrix initialisation, whose fixed points agree with the Bayes-optimal error in every region of parameters the paper investigates.

## Limits

- The teacher is a one-hidden-layer network with a quadratic activation, the inputs are standard Gaussian and the labels are noiseless or additive Gaussian noise; the paper does not treat other activations, depths or data.
- The error is given as the fixed point of state evolution, and the two conjectures behind it, universality and the free entropy of a matrix generalized linear model, are not proved.