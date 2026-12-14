---
type: paper
title: "The Lottery Ticket Hypothesis: Finding Sparse, Trainable Neural Networks"
authors: [Jonathan Frankle, Michael Carbin]
year: 2019
venue: International Conference on Learning Representations (ICLR) 2019
arxiv: "1803.03635"
summary: Shows that iterative magnitude pruning uncovers sparse subnetworks which, reset to their original initialization, train to the accuracy of the dense network in small vision models.
review: draft
---

## What it shows

- States the lottery ticket hypothesis: a dense, randomly initialized feed-forward network contains a subnetwork that, trained in isolation from its original initialization, matches the dense network's test accuracy in at most the same number of iterations with far fewer parameters.
- Introduces iterative magnitude pruning with resetting as a procedure for finding such subnetworks, and reports that the winning tickets it finds are 10–20% of the original size or less, meeting or exceeding the original network's test accuracy in at most the same number of iterations. The experiments are in LeNet-300-100 on MNIST and Conv-2/4/6 on CIFAR-10.
- Reports that VGG-19 and ResNet-18 on CIFAR-10 do not yield winning tickets at the original higher learning rate. A lower learning rate or learning rate warmup is needed; for VGG-19 the lower learning rate alone brings the subnetworks within 1 percentage point of the dense network without matching it, and warmup makes winning tickets possible.
- Reports that randomly reinitializing a winning ticket's remaining weights removes most of its advantage, while keeping the mask.

## Limits

The experiments are image classification on MNIST and CIFAR-10. The hypothesis is stated in general but tested only in these feed-forward and convolutional networks. The authors state separately that they conjecture, but do not empirically show, that SGD seeks out and trains a well-initialized subnetwork.
