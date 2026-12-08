---
type: paper
title: "Understanding deep learning requires rethinking generalization"
authors: [Chiyuan Zhang, Samy Bengio, Moritz Hardt, Benjamin Recht, Oriol Vinyals]
year: 2017
venue: International Conference on Learning Representations (ICLR) 2017
arxiv: "1611.03530"
summary: Standard deep networks fit random labels and random pixels perfectly, so their generalization cannot be explained by capacity or explicit regularization alone.
review: draft
---

## What it shows

- State-of-the-art convolutional networks trained with stochastic gradient descent fit a completely random labeling of CIFAR-10 with zero training error, and their test error is then at chance.
- The same networks fit shuffled pixels, random pixels and Gaussian noise, so the ability to fit is not specific to natural images.
- With a fraction of the labels corrupted independently at random, the networks fit the training set perfectly for every corruption level. Test error rises gradually with the corruption level and approaches the chance level as the corruption tends to one.
- Explicit regularization is neither necessary nor sufficient for generalization. Most of the networks still fit random labels with weight decay or dropout on, but AlexNet with weight decay is an exception and fails to converge on random labels.
- A construction with depth-two ReLU networks shows that a network with more parameters than data points can represent any labeling of the data.

## Limits

The experiments are on image classification with convolutional networks and multilayer perceptrons. They establish that fitting noisy labels is possible and that generalization on clean test data can survive some label corruption; they do not identify the mechanism, and they are not a test of the theory of benign overfitting in linear regression. The theoretical construction is about expressivity, not about which interpolating solution training finds.
