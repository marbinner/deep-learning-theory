---
type: paper
title: "Accuracy on the Line: on the Strong Correlation Between Out-of-Distribution and In-Distribution Generalization"
authors: [John Miller, Rohan Taori, Aditi Raghunathan, Shiori Sagawa, Pang Wei Koh, Vaishaal Shankar, Percy Liang, Yair Carmon, Ludwig Schmidt]
year: 2021
venue: Proceedings of the 38th International Conference on Machine Learning, PMLR 139, 7721–7735
arxiv: "2107.04649"
summary: Across architectures and shifts, accuracy on a shifted test set lies near a fixed function of accuracy on the original one, a line in probit-transformed accuracies; with a Gaussian theorem and a conjecture.
review: draft
---

## What it shows

- Empirically, over a wide range of models — classical methods like logistic regression, nearest neighbours, kernel machines and random forests, and convolutional networks, vision transformers and self-supervised models — and a wide range of distribution shifts (CIFAR-10 → CIFAR-10.1, CIFAR-10.2, CINIC-10, STL-10 and the fog and brightness corruptions of CIFAR-10-C; ImageNet → ImageNet-V2; the YCB-Objects pose task; FMoW-WILDS and iWildCam-WILDS), a model's accuracy on a shifted test set is strongly correlated with its accuracy on the unshifted one, with the trend close to a fixed line and nearly invariant to architecture, hyperparameters, training duration and training-set size (Section 3, Section 3.2, Table 1).
- Defines the correlation property for a pair of distributions and a family of models (Definition 1): for every model in the family, the loss on the shifted distribution lies within a fixed error α of a fixed monotone transform γ of the expected loss on the original one — with the accuracy as the loss and γ a line in the probit domain, the linear trend — and conjectures that models trained by empirical risk minimization satisfy the 1%-approximate version of it for shifts like CIFAR-10 → CIFAR-10.1, with that γ (Conjecture 1).
- Proves that in a Gaussian model of linear classification, where the shift rescales the noise by γ and moves the class means by a random direction of length β, the probit-transformed accuracy on the shifted distribution is within (β/(γσ))·sqrt(2 log(2/δ)/d) of (α/γ) times the probit-transformed accuracy on the original one, with probability at least 1 − δ over the shift, whenever the shift direction is independent of the classifier (Theorem 1).
- Shows where the line breaks: weak or structured shifts — a covariance-matched Gaussian corruption of CIFAR-10 keeps the trend while isotropic Gaussian noise gives a much weaker correlation (R² = 0.93 vs 0.44) — and pretrained models whose pretraining saw information about the shift, or zero-shot predictions on a shift toward a different task (Sections 4, 5, 7.2).

## Limits

- The linear trend is empirical: its strength is measured by R² of a fitted line on each testbed, and some testbeds (Camelyon17-WILDS, isotropic Gaussian noise on CIFAR-10-C) depart from it.
- The theorem holds for linear classifiers on Gaussian class-conditional distributions under a mean shift and a rescaled isotropic noise, with the shift direction independent of the classifier; adversarial shifts that depend on the classifier break the bound (Section 7.2).
- The conjecture is explicitly not a proof: the paper's experiments "give evidence ... but are not ultimate proof" (Section 9).