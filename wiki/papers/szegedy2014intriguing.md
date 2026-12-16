---
type: paper
title: "Intriguing properties of neural networks"
authors: [Christian Szegedy, Wojciech Zaremba, Ilya Sutskever, Joan Bruna, Dumitru Erhan, Ian Goodfellow, Rob Fergus]
year: 2013
venue: "International Conference on Learning Representations (ICLR) 2014"
arxiv: "1312.6199"
summary: Reports that images misclassified after an imperceptible perturbation found by maximizing the prediction error, and that these examples fool networks trained with different hyperparameters or on a different subset of the data.
review: draft
---

## What it shows

- Names adversarial examples: a hardly perceptible perturbation, found by maximizing the network's prediction error, that makes the network misclassify an image, on MNIST, on a binary car classifier trained on top of the features of the unsupervised network "QuocNet", and on AlexNet on ImageNet.
- Defines the minimum-distortion problem of Szegedy et al. as the closest image to the input that the classifier labels a given target, computed approximately by a box-constrained L-BFGS on a penalty objective, and reports that for every network studied it generated adversarial examples that are visually hard to distinguish from the original.
- Reports cross-model generalization: a relatively large fraction of the examples misclassified by one network are misclassified by networks trained from scratch with different hyperparameters, including different numbers of layers and regularization strengths.
- Reports cross-training-set generalization: a relatively large fraction of the examples are misclassified by networks trained from scratch on a disjoint subset of the training data.
- Reports preliminary evidence on MNIST that training a two-layer non-convolutional network on a pool of adversarial examples mixed into the original training set reached a test error below 1.2%, against 1.6% with weight decay alone.
- Analyzes the instability spectrally: the norm of the gradient of the loss with respect to the input bounds how far the output can move, and the paper notes that small bounds rule adversarial examples out while large bounds do not imply their existence.

## Limits

The distortions are measured in pixel norms on small models and on AlexNet, and the cross-model and cross-training-set results are reported as fractions of examples misclassified without a controlled comparison across architectures. The spectral analysis gives a bound, not a construction: the paper itself says that large bounds do not automatically translate into the existence of adversarial examples, while small bounds rule them out. The paper does not say why the perturbations transfer.
