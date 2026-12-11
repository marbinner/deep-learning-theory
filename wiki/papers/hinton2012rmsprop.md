---
type: paper
title: "Neural Networks for Machine Learning, Lecture 6e: rmsprop: Divide the gradient by a running average of its recent magnitude"
authors: [Geoffrey E. Hinton, Nitish Srivastava, Kevin Swersky]
year: 2012
venue: "Neural Networks for Machine Learning, Lecture 6e"
url: "https://www.cs.toronto.edu/~tijmen/csc321/slides/lecture_slides_lec6.pdf"
summary: "Introduces RMSProp, which divides the gradient for each weight by the square root of a running average of its recent squared magnitude, as a mini-batch version of rprop."
aliases: ["hintonrmsprop"]
review: draft
---

## What it shows

- Presents RMSProp as a mini-batch version of rprop: rprop is equivalent to dividing the gradient by the size of the gradient, and with mini-batches that divisor differs from one batch to the next, so RMSProp forces the divisor to be similar for adjacent mini-batches by keeping a moving average of the squared gradient for each weight (the slide "rmsprop: A mini-batch version of rprop").
- Gives the moving average as `MeanSquare(w, t) = 0.9 MeanSquare(w, t-1) + 0.1 (∂E/∂w)^2`, with the decay fixed at 0.9, and reports that dividing the gradient by the square root of this average makes the learning work much better, attributing the observation to unpublished work by Tijmen Tieleman.
- Reports on combining RMSProp with standard momentum, that momentum does not help as much as it normally does and needs more investigation, and with Nesterov momentum, that it works best if the RMS of the recent gradients is used to divide the correction rather than the jump in the direction of accumulated corrections (the slide "Further developments of rmsprop").
- Lists other methods related to RMSProp, among them a version by Yann LeCun's group in "No more pesky learning rates" (the slide "Further developments of rmsprop").

## Limits

The lecture gives no pseudocode, no initialization of the average and no small constant in the denominator, and it reports no experiment: the statement that the rule works better is attributed to unpublished work by Tijmen Tieleman. It gives no convergence analysis and no quantitative comparison with other optimizers.
