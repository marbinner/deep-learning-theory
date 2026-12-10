---
type: paper
title: "Critical Learning Periods in Deep Neural Networks"
authors: [Alessandro Achille, Matteo Rovere, Stefano Soatto]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2019"
arxiv: "1711.08856"
summary: "Reports that an early blur deficit permanently impairs the accuracy of a trained image classifier, that high-level deficits leave no lasting effect, and that deficit sensitivity tracks the Fisher information of the weights."
review: draft
---

## What it shows

- A convolutional network trained on CIFAR-10 with a cataract-like blur that is removed after the first $t_0$ epochs keeps the impaired accuracy unless the blur is removed within the first 40--60 epochs, when the error can be up to three times the baseline error (Section 2, Figure 1); see [[Early deficits in CIFAR-10 training permanently impair deep networks]].
- Deficits that leave the low-level statistics of the images intact — a vertical flip of the images, a permutation of the output labels — leave no lasting effect: the network recovers its baseline accuracy after the deficit is removed (Section 2, Figure 2).
- The critical period is not an artifact of one architecture or optimizer: it appears on MNIST with a fully connected network and on CIFAR-10 with a ResNet-18, with a constant learning rate and with Adam, grows with the depth of the convolutional network, and lengthens with the weight decay (Section 2, Figures 2 and 3).
- The trace of the Fisher information matrix of the weights rises rapidly and then falls while the test accuracy keeps improving, and the sensitivity to a blur deficit tracks this curve; the authors read the fall as a loss of "Information Plasticity" that ends the critical period (Section 3, Figures 4 and 5).

## Limits

- The evidence is empirical, on image classification tasks with a few architectures and optimizers; the paper states no theorem.
- The explanation offered in Section 3 — that the critical period is the crossing of a curvature bottleneck, and that the loss of Information Plasticity ends it — is an interpretation of the Fisher-information traces, not a proved account of the deficit experiments.
- The comparison with biological critical periods is qualitative: the authors present the similarity as suggestive, and their networks have no biochemical plasticity to modulate.