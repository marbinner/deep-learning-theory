---
type: paper
title: "Intriguing properties of neural networks"
authors: [Christian Szegedy, Wojciech Zaremba, Ilya Sutskever, Joan Bruna, Dumitru Erhan, Ian J. Goodfellow, Rob Fergus]
year: 2014
venue: "International Conference on Learning Representations (ICLR) 2014"
arxiv: "1312.6199"
summary: Reports that images misclassified after an imperceptible perturbation found by maximizing the prediction error, and that these examples fool networks trained with different hyperparameters or on a different subset of the data.
review: draft
---

## What it shows

- Names adversarial examples: a hardly perceptible perturbation, found by maximizing the network's prediction error, that makes the network misclassify an image, on MNIST, a convolutional car classifier ("QuocNet") and AlexNet on ImageNet.
- Defines the minimum-distortion problem of Szegedy et al. as the closest image to the input that the classifier labels a given target, computed approximately by a box-constrained L-BFGS on a penalty objective, and reports that for every network studied the closest adversarial examples are visually hard to distinguish from the original.
- Reports cross-model generalization: a relatively large fraction of the examples misclassified by one network are misclassified by networks trained from scratch with different hyperparameters, including different numbers of layers and regularization strengths.
- Reports cross-training-set generalization: a relatively large fraction of the examples are misclassified by networks trained from scratch on a disjoint subset of the training data.
- Reports preliminary evidence that training on a mixture of adversarial and clean examples regularized a two-layer network on MNIST.
- Analyzes the instability spectrally: the norm of the gradient of the loss with respect to the input bounds how far the output can move, and the paper reports that large bounds do not rule adversarial examples out while small ones do.

## Limits

The distortions are measured in pixel norms on small models and on AlexNet, and the cross-model and cross-training-set results are reported as fractions of examples misclassified without a controlled comparison across architectures. The spectral analysis gives a bound, not a construction: the paper itself says that large bounds do not automatically translate into the existence of adversarial examples. The paper does not say why the perturbations transfer.
