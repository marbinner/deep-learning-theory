---
type: paper
title: "Prevalence of neural collapse during the terminal phase of deep learning training"
authors: [Vardan Papyan, X. Y. Han, David L. Donoho]
year: 2020
venue: "Proceedings of the National Academy of Sciences 117(40), 24652–24663"
arxiv: "2008.08186"
doi: 10.1073/pnas.2015509117
summary: Measures last-layer features and classifiers of trained image classifiers and reports that they collapse onto a simplex equiangular tight frame during the terminal phase of training.
review: draft
---

## What it shows

- Names the terminal phase of training (TPT) and reports four properties of the last-layer features and classifier during it: within-class variability collapses (NC1), the class means form a simplex equiangular tight frame (NC2), the classifier becomes proportional to the class means (NC3), and the classifier's decision agrees with the nearest class center (NC4).
- Measures these properties on VGG, ResNet and DenseNet networks trained on MNIST, FashionMNIST, SVHN, CIFAR10, CIFAR100, STL10 and ImageNet, 480 models in all.
- Proves that an abstract feature-design problem, in which class means are codewords sent through white Gaussian noise and decoded linearly, has the simplex ETF as its unique optimal codebook, up to rotation (their Theorem 5).
- Proves that if the within-class covariance vanishes and the class means form a simplex ETF, then the optimal linear classifier on fixed features is self-dual and agrees with the nearest class center, for the squared loss (their Theorem 2) and for the max-margin classifier (their Theorem 4).
- Reports that test accuracy and adversarial robustness improve during TPT on most of the dataset–network combinations.

## Limits

The empirical results describe the four properties as the network is trained; they do not prove that a trained deep network must reach that state. The theorems condition on the properties (NC1)–(NC2) or on an abstract coding model, and do not derive collapse from the training objective of a deep network. The claims about generalization and robustness rest on measurements, not on a theorem. The appendix to Theorem 5 assumes without loss of generality that the codewords lie in a space whose dimension is the number of classes, and bounds their norms by one.
