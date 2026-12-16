---
type: paper
title: "The Early Phase of Neural Network Training"
authors: [Jonathan Frankle, David J. Schwab, Ari S. Morcos]
year: 2020
venue: International Conference on Learning Representations (ICLR) 2020
arxiv: "2002.10365"
summary: Examines early training in vision networks, where rewinding benefits saturate within 500 to 2000 iterations, signs and weight distributions do not capture the state, and pretraining can approximate it.
review: draft
---

## What it shows

- Measures telemetry of five convolutional networks on CIFAR-10 during their first 4,000 iterations, describing three sub-phases in which gradient magnitude, weight magnitude, sign changes and distance from initialization change rapidly and then decelerate (Section 4 and Figure 3).
- Finds that iterative magnitude pruning with rewinding on ResNet-20 for CIFAR-10 matches the dense network at 16.8% of the weights remaining from rewinding iteration 500, with essentially no further improvement past iteration 2000 (Section 3 and Figure 1).
- Perturbs the weights of an IMP subnetwork at the rewinding iteration. In the deeper ResNet-20, the signs of the weights at iteration 500 or 2000 are not sufficient to preserve performance when the magnitudes from initialization are used instead; shuffling the weights globally or within layers reduces accuracy to that of the original initialization; and deforming the weights generally lowers accuracy in proportion to the standard deviation of the effective noise, with mixes of signs and magnitudes from different times the exception (Sections 5.1 to 5.3).
- Measures the data dependence of the early phase: pretraining on random labels does not help and longer pretraining hurts; self-supervised rotation prediction yields trainable subnetworks after 40 epochs, about 32 times the supervised duration; 4× blurred inputs with correct labels succeed after 40 epochs; combining blur and rotation fails on ResNet-20 but succeeds on VGG-13; pretraining an already sparse subnetwork on rotation gives no benefit (Section 6 and Appendix B).

## Limits

The study is empirical, on image classification with five convolutional networks, and the main body reports ResNet-20 on CIFAR-10; it does not prove a mechanism for why the early phase matters, and it does not identify a single statistic that predicts which sparse subnetwork will succeed. The experiments use weight decay $10^{-4}$ and data augmentation, and the paper does not name the training loss.
