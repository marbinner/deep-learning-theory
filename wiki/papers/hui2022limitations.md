---
type: paper
title: "Limitations of Neural Collapse for Understanding Generalization in Deep Learning"
authors: [Like Hui, Mikhail Belkin, Preetum Nakkiran]
year: 2022
venue: "arXiv preprint"
arxiv: "2202.08384"
summary: Separates collapse on the training set from collapse on the test set and reports that test collapse does not occur and that more train collapse can hurt transfer.
review: draft
---

## What it shows

- Defines train collapse and weak and strong test collapse, making the dependence on the training set and on the number of training steps explicit.
- Argues that strong test collapse is infeasible in practice, because it would require a Bayes-optimal classifier to be readable from the features at every sample size.
- Measures ResNet18 and DenseNet201 on MNIST, FashionMNIST, CIFAR10 and SVHN, ResNet50 and DenseNet201 on STL10, and VGG11 on all five, and reports that within-class variance collapses on the training set in most settings — not on CIFAR10, SVHN and STL10 — but not on the test set.
- Reports that, as the training-set size grows, the train variance increases while the test variance decreases, so the two need not move together.
- Reports that checkpoints with more train collapse transfer worse to a downstream task, for a fully connected network on MNIST and ResNet18 on CIFAR10.
- Offers preliminary evidence that collapse spreads from the last layer to earlier layers during training.

## Limits

The paper measures approximate degrees of collapse at finite training time; its definitions involve a limit in training time that the experiments cannot reach. It studies the weakest property, variability collapse (NC1), and does not test the simplex-ETF, self-duality or nearest-class-center properties. The statement that neural collapse is primarily an optimization phenomenon is the authors' conclusion from these measurements, not a theorem.
