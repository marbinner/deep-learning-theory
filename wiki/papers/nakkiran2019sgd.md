---
type: paper
title: "SGD on Neural Networks Learns Functions of Increasing Complexity"
authors: [Preetum Nakkiran, Gal Kaplun, Dimitris Kalimeris, Tristan Yang, Benjamin L. Edelman, Fred Zhang, Boaz Barak]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1905.11604"
summary: Measures how much of the performance of an SGD-trained network is explained by simpler classifiers, and reports that a linear classifier explains the early phase and that classifiers of increasing complexity explain later phases.
review: draft
---

## What it shows

- Defines a mutual-information measure of how much of the performance of one classifier is explained by another (Definition 1, Section 2.2).
- Reports that in the first phase of training almost all of the performance of a network on four binary classification tasks is explained by a linear classifier, and that the correlation with that classifier persists after the network fits the training set (Section 3). See [[SGD learns a linear classifier before a nonlinear one]].
- Reports that on CIFAR-10 the phases in which classifiers of two, four and six convolutional layers explain the network succeed one another, which the authors read as evidence that SGD learns functions of increasing complexity (Section 4). See [[SGD learns functions of increasing complexity]].
- Proves in a sparse linear classification model that an overparameterized classifier trained by SGD from an initialization near the simple classifier keeps the population accuracy of that classifier while fitting the training set (Theorem 1, Section 5).

## Limits

The empirical results are for binary classification with CNNs and MLPs on binary MNIST, CIFAR-10 and a synthetic sinusoid task, and the notion of complexity in Section 4 is the number of convolutional layers, which the authors say may not be the right measure. The theoretical result is for a linear classifier on a sparse data distribution with $n = o(\sqrt{d})$ samples and a bounded initialization, not for a deep network.
