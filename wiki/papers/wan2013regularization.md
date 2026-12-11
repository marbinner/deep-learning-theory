---
type: paper
title: "Regularization of Neural Networks using DropConnect"
authors: [Li Wan, Matthew Zeiler, Sixin Zhang, Yann LeCun, Rob Fergus]
year: 2013
venue: "Proceedings of the 30th International Conference on Machine Learning, PMLR 28(3):1058-1066"
url: "https://proceedings.mlr.press/v28/wan13.html"
aliases: ["Wan et al. 2013"]
summary: Introduces DropConnect, which sets a random subset of the weights of a fully connected layer to zero for each training example, and gives a bound and image-classification results.
review: draft
---

## What it shows

- DropConnect sets each connection of a fully connected layer to zero independently with probability `1-p` and draws a new mask for every training example, so that each unit receives input from a random subset of the units below it; the biases are masked as well, and the mask is applied to the gradient so that only the connections active in the forward pass are updated (Section 2.2 and Section 3.1).
- It calls DropConnect the generalization of Dropout from the output units of a layer to the layer's connections, and writes its output as `r = a((M ⊙ W)v)` with a binary mask `M` whose entries are drawn independently (Section 2.2, Equation (3)).
- At inference it approximates the average of the layer's output over all masks by matching the mean and variance of each pre-activation to a Gaussian, drawing samples from it, and averaging the activations (Section 3.2, Algorithm 2).
- It derives an upper bound on the empirical Rademacher complexity of the whole network in terms of that of the feature extractor, with a factor that is linear in the probability `p` of keeping an element (Section 4, Equation (5); Theorem 1 in Section 8.2).
- On MNIST, CIFAR-10, SVHN and NORB it compares no regularization, Dropout and DropConnect in the fully connected layers, and reports that voting over five trained networks gives error rates of 0.21% on MNIST, 9.41% on CIFAR-10, 1.94% on SVHN and 3.23% on NORB (Section 6, Tables 2 to 7).

## Limits

- The paper applies DropConnect to fully connected layers only, and says the technique is suitable for those layers; the feature extractors are convolutional or locally connected networks that are trained without it (Section 1 and Section 3).
- The generalization bound is an upper bound on a Rademacher complexity, under bounds on the norms of the weight matrix of the DropConnect layer and of the softmax layer (Section 4).
- The paper says the inference scheme is only an approximation in the case of a multi-layer network, and reports that it works well in the experiments (Section 3.2 and Section 6).
- The experiments use the particular convolutional feature extractors, augmentation and annealing schedules of Section 6, and the reported numbers are for those settings.