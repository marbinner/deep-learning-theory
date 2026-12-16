---
type: paper
title: "Maximal Initial Learning Rates in Deep ReLU Networks"
authors: [Gaurav Iyer, Boris Hanin, David Rolnick]
year: 2023
venue: "International Conference on Machine Learning (ICML) 2023"
arxiv: "2212.07295"
summary: Introduces the maximal initial learning rate of a finite fully connected ReLU network, finds an empirical power law in depth times width, and proves bounds on the expected largest Hessian eigenvalue at initialization.
review: draft
---

## What it shows

- Defines the maximal initial learning rate as the largest constant learning rate at which a randomly initialized network reaches a threshold validation accuracy within a fixed small number of epochs, and estimates it by binary search (Section 3.1).
- For constant-width fully connected ReLU networks of sufficiently large width/depth, trained by SGD with Kaiming normal initialization, batch size 128, a small learning rate on the input layer and threshold accuracy of a linear classifier, the source reports a power law between the expected maximal initial learning rate and depth times width with exponent about 0.7, and reports that the maximal initial learning rate exceeds two over the top initial Hessian eigenvalue at initialization (Section 4.1 and Section 4.2).
- Proves that for a zero-bias ReLU network with independent Gaussian weights of variance twice the inverse fan-in, constant widths and empirical MSE loss, the expected largest Hessian eigenvalue at initialization is at most of order width times depth, with a matching lower bound on the expected inverse threshold (Theorem 1 and Corollary 2). LeCun initialization changes the constant by a depth-dependent factor.
- Appendix G reports a preliminary ResNet-20 experiment comparing the maximal initial learning rate with a tuned constant learning rate and a scheduler; it does not prove a step-size threshold for residual networks.

## Limits

- The experiments are for constant-width, fully connected ReLU networks trained by vanilla SGD at fixed batch size, mostly on MNIST and CIFAR-10; the source names non-constant widths, other activations, convolutional layers, normalization, adaptive optimizers and schedules as future work (Section 6).
- The source defines the maximal initial learning rate by reaching a validation-accuracy threshold within ten epochs, not by divergence of the training loss, and notes that training at that rate can become unstable later in training (Section 2 and Appendix A).
- The Hessian bounds hold at initialization for the empirical MSE loss and Gaussian weights; they do not bound the maximal recoverable step size or the Hessian during training.
- The ResNet-20 experiment is labeled preliminary and is not developed into a theorem; the paper's main empirical scaling covers fully connected networks only.
