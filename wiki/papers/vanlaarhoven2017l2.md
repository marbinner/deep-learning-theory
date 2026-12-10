---
type: paper
title: "L2 Regularization versus Batch and Weight Normalization"
authors: ["Twan van Laarhoven"]
year: 2017
venue: "Conference on Neural Information Processing Systems (NIPS 2017)"
arxiv: "1706.05350"
summary: Shows that with batch, weight or layer normalization the L2 penalty does not constrain the function the network computes and instead sets the scale of the weights and through it the effective learning rate.
review: draft
---

## What it shows

- **With normalization, the penalized objective depends on the scale of the weights only.** If the output of a layer is unchanged when its weight vector is scaled by a positive factor, then the penalty on the scaled weights is the penalty on the unscaled ones times the square of that factor, so the value of the penalty coefficient does not change the function at an optimum, only the scale at which it is represented (Section 2).
- **The scale of the weights sets the effective learning rate** (Section 3.1): a gradient step at a given scale is the same update on the normalized weights with a learning rate divided by the square of the scale for SGD and momentum, and divided by the scale for RMSProp and Adam, so that weight decay, by lowering the scale, raises the effective learning rate instead of simplifying the function.
- **The scale that training reaches balances the decay and the gradient noise** (Section 4): with a model of the gradient as Gaussian noise the stationary weight norm is of order the learning rate over the decay coefficient to the power one quarter for SGD and one third for RMSProp and Adam, which makes the optimal learning rate proportional to the inverse of the decay coefficient and to its inverse square root respectively.
- **The measurements agree** (Section 6): on CIFAR-10 with a batch-normalized four-layer convolutional network, the weight norm follows the predicted powers of the learning rate and the decay coefficient, the test error is roughly constant along curves of constant effective learning rate, and normalizing the weights after every step removes most of the effect of the decay coefficient.

## Limits

- The derivation is an algebraic identity for a scale-invariant network; it says what the updates do, not that the resulting test error is better or worse.
- The experiments are on one dataset (CIFAR-10), one convolutional network and four update rules; the source reports no language model or transformer.
- The source states in its Discussion that it knows of no first-order method that fully removes the dependence of the effective learning rate on the scale, and that the decrease of the effective learning rate from a growing weight norm may sometimes be desirable.
