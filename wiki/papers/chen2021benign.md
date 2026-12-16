---
type: paper
title: "Benign Overfitting in Adversarially Robust Linear Classification"
authors: [Jinghui Chen, Yuan Cao, Quanquan Gu]
year: 2021
venue: arXiv preprint
arxiv: "2112.15250"
summary: Bounds the standard and adversarial risks of a linear classifier trained by gradient descent on the worst-case exponential loss over a norm ball, on a sub-Gaussian mixture with label noise, showing overfitting can be benign.
review: draft
---

## What it shows

- Defines the adversarial risk of a classifier as the probability that some input of the perturbation ball around a fresh example is misclassified, and trains a linear classifier by gradient descent on the sum over the training set of the worst-case exponential loss over the perturbation ball (Sections 1 and 3).
- Proves that on the sub-Gaussian mixture with label noise of [[chatterji2020finite]], the standard risk of the adversarially trained classifier is at most the noise level plus an exponential term (Theorem 4.4), and that the adversarial risk is bounded the same way with an extra radius-dependent term in the exponent, depending on whether the perturbation norm is at most 2 or above it (Theorem 4.8).
- Reads the bounds as benign overfitting in adversarial training: with the class-mean norm a power of the dimension between one quarter and one half power, the risks approach the noise level as the dimension grows, although the training error reaches zero (Remarks 4.6 and 4.10, Section 6).
- Reports that the bound at a perturbation radius of zero reduces to the standard-risk bound of [[chatterji2020finite]], and that a larger radius worsens the adversarial risk, which the source's experiments on synthetic data confirm (Remark 4.7, Figure 1).

## Limits

The theorems are for a linear classifier, an exact inner maximization over the $\ell_p$ ball, gradient descent started at zero with step sizes of order $1/(d n)$, and a sub-Gaussian mixture with label-flip noise; the source says the extension to neural networks is future work (Section 7). The experiments are on synthetic data with 50 training samples. The arXiv record lists no journal reference.
