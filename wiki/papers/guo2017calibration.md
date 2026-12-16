---
type: paper
title: "On Calibration of Modern Neural Networks"
authors: [Chuan Guo, Geoff Pleiss, Yu Sun, Kilian Q. Weinberger]
year: 2017
venue: "Proceedings of the 34th International Conference on Machine Learning (ICML 2017), PMLR 70:1321–1330"
arxiv: "1706.04599"
summary: Finds modern deep networks poorly calibrated, observes depth, width, weight decay and batch normalization as factors associated with calibration without claiming causality, and reports temperature scaling repairs most of it.
review: draft
---

## What it shows

- **What calibration is, and how it is measured** (Section 2, Eq. (1), Eq. (3)): a network whose output is a class prediction and a confidence is perfectly calibrated when the probability that the predicted class is right, given the confidence, equals the confidence for every value of it. The paper measures the gap by the expected calibration error (ECE), the bin-size-weighted average of the difference between the accuracy and the mean confidence of a bin, and displays it in reliability diagrams.
- **Modern networks are miscalibrated** (Section 1 and Section 3, Figures 1 and 2): on CIFAR-100 a 110-layer ResNet has an average confidence substantially above its accuracy, while a 5-layer LeNet has an average confidence close to it; ECE grows with depth and width, and training with Batch Normalization or with less weight decay is associated with worse calibration. In its experiments most datasets and models show ECE between 4% and 10%, with SVHN and Reuters below 1%.
- **Post-processing methods, and temperature scaling** (Section 4 and Section 5, Table 1): histogram binning, isotonic regression, Bayesian binning into quantiles, Platt scaling and its vector and matrix variants, and temperature scaling, a one-parameter rescaling of the logits fitted on a validation set. On most vision rows of Table 1 temperature scaling attains the lowest ECE of the methods compared, for example on CIFAR-100 ResNet 110; but Table 1 has vision rows where histogram binning is lower (Cars ResNet 50, 1.74% against 2.35%, and CIFAR-10 ResNet 110, 0.58% against 0.83%). Temperature scaling leaves every predicted class unchanged.
- **Why confidence and accuracy come apart** (Section 3): after a network classifies almost all training examples correctly, the negative log likelihood can still fall by raising the confidence of the predictions, so a network can improve its accuracy while its probabilities become worse.

## Limits

- The paper calls the relation between capacity, normalization, weight decay and calibration an observation and says it cannot claim causality (Section 3).
- Calibration is measured by ECE with 15 equal-width bins on the test sets of the experiments; the paper does not state a bound on the calibration error of any network.
- The temperature is fitted on a validation set drawn from the same distribution as the test set (Section 4), and the paper's comparison of methods is on its own datasets and architectures.
