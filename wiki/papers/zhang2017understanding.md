---
type: paper
title: "Understanding deep learning requires rethinking generalization"
authors: [Chiyuan Zhang, Samy Bengio, Moritz Hardt, Benjamin Recht, Oriol Vinyals]
year: 2017
venue: "International Conference on Learning Representations (ICLR 2017)"
arxiv: "1611.03530"
summary: Shows that standard convolutional networks and multilayer perceptrons fit random labels and random pixels, and proves that two-layer ReLU networks can represent any labelling of a finite sample.
review: draft
---

## What it shows

- Trains Inception, AlexNet and multilayer perceptrons on CIFAR-10, and Inception V3 on ImageNet, with the true labels replaced by random labels. The networks fit the random labels, with training accuracy at or near 100% on CIFAR-10 and 95.20% top-1 on ImageNet, while test error is at the chance level. See [[Deep networks fit random labels]].
- The networks tested also fit the data when the images are replaced by shuffled pixels, independent random pixels or Gaussian noise. With partially corrupted labels, they fit every training set and test error rises steadily to the chance level as the corruption increases. See [[Deep networks fit corrupted labels and lose accuracy gradually]].
- Explicit regularization, including weight decay, dropout and data augmentation, is not necessary for fitting random labels, and does not by itself explain generalization on the true labels. See [[Explicit regularization does not reliably prevent fitting random labels]].
- Proves that a two-layer ReLU network with $2n+d$ weights can represent any function on a sample of $n$ points in $\mathbb{R}^d$. See [[Two-layer ReLU networks can represent any labelling of a finite sample]].
- In the linear case, observes that solving the kernel system for its coefficients fits the training labels exactly, and reports test errors of 1.2% on MNIST and 46% on CIFAR-10 without preprocessing, and 0.6% and 17% with the preprocessing of Table 3.

## Limits

The experiments concern image classification on CIFAR-10 and ImageNet with the listed architectures, optimizers and hyperparameters. The theoretical result is about representation, not about which function stochastic gradient descent finds. The authors do not identify the reason optimization remains easy on random labels, and their experiments do not identify the property that makes large networks generalize on real data.