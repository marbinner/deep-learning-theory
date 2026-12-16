---
type: paper
title: "Which Features are Learnt by Contrastive Learning? On the Role of Simplicity Bias in Class Collapse and Feature Suppression"
authors: [Yihao Xue, Siddharth Joshi, Eric Gan, Pin-Yu Chen, Baharan Mirzasoleiman]
year: 2023
venue: "International Conference on Machine Learning (ICML 2023)"
arxiv: "2305.16536"
summary: "Analyzes which features supervised and unsupervised contrastive learning learn under a linear model, attributing class collapse and feature suppression to minimum-norm simplicity bias."
review: draft
---

## What it shows

- Sets up a high-dimensional sparse-coding data model with a class feature, a subclass feature and other discriminative features, a linear model, and the unsupervised and supervised spectral contrastive losses (Section 3).
- Proves that the minimum-norm minimizer of the supervised contrastive loss has zero alignment with the subclass feature (class collapse) while some minimizers do not, and that gradient descent learns the subclass feature early and then unlearns it in simulations and ResNet-18 experiments on CIFAR-100 (Section 4, Theorems 4.4, 4.5 and 4.7).
- Proves that the minimum-norm minimizer of the unsupervised contrastive loss drops a class feature when easier discriminative features fill a limited embedding dimension (Theorem 5.1), and that high-dimensional irrelevant features preserved by imperfect augmentation can suppress the class feature even at unlimited width (Theorem 5.4). See [[Minimum-norm contrastive minimizers drop a class feature when easier features fill the embedding]].
- Proves that a weighted sum of supervised and unsupervised contrastive losses can learn both the class and subclass features when each loss alone suffers collapse or suppression (Theorem 6.1), and reports experiments varying embedding size and joint loss (Tables 2–4).

## Limits

- The theorems are for a linear model under a specific high-dimensional sparse-coding data distribution, random augmentation and spectral contrastive losses; the empirical checks on neural networks are finite experiments, not proofs.
- The paper attributes feature suppression and class collapse to the simplicity (minimum-norm) bias of (S)GD, which it states as an explanation supported by the theory of minimum-norm minimizers and numerical trajectories rather than a proved theorem about finite-time SGD in arbitrary networks.
