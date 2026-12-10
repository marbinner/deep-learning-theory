---
type: paper
title: "Geometry of Optimization and Implicit Regularization in Deep Learning"
authors: [Behnam Neyshabur, Ryota Tomioka, Ruslan Salakhutdinov, Nathan Srebro]
year: 2017
venue: "arXiv preprint"
arxiv: "1705.03071"
summary: A survey chapter that reads the good generalization of large networks as implicit regularization of the optimizer, reports test error falling as the width grows past zero training error, and proposes Path-SGD.
review: draft
---

## What it shows

- Argues from experiments with two-layer ReLU networks on MNIST and CIFAR-10 that test error keeps falling as the number of hidden units grows past the number needed for zero training error, and that past the number of training examples the generalization error does not go up: 32 hidden units already attain zero training error on MNIST, and past that size its test error keeps decreasing as the width grows.
- Reads that behaviour as implicit regularization by the optimization procedure, and says that the vast majority of the global minima of the training error of a large network would overfit horribly, while the optimizer directs it to a low-complexity one.
- Studies the geometry of the parameter space of ReLU networks, in which rescaling a node's incoming and outgoing weights by the same factor leaves the computed function unchanged, and argues that the Euclidean geometry of gradient descent is not the right one for it.
- Proposes Path-SGD, approximate steepest descent with respect to a path regularizer, as an optimization method attuned to that geometry, and reports that it reaches the same objective faster and with better test error than gradient descent and AdaGrad on the classification tasks it tries.

## Limits

- It is a survey chapter written as part of a research compendium, and its arXiv record says that it overlaps substantially with an earlier paper by the same authors. Its width experiments are for two-layer ReLU networks on MNIST and CIFAR-10 downsampled to 100 pixels; its Path-SGD experiments are for two-hidden-layer networks of 4000 units on MNIST, CIFAR-10, CIFAR-100 and SVHN.
- The claim that the optimization selects a low-complexity solution is an explanation offered for the measurements, not a theorem; the paper gives no bound and no analysis of what complexity is being minimized.
- The paper says explicitly that it includes no explicit regularization, neither as a penalty term nor by modifying the optimization through drop-outs, weight decay or one-pass stochastic methods, and that it runs its stochastic method to convergence.
