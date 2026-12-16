---
type: paper
title: "Label Noise in Adversarial Training: A Novel Perspective to Study Robust Overfitting"
authors: [Chengyu Dong, Liyuan Liu, Jingbo Shang]
year: 2022
venue: "Conference on Neural Information Processing Systems (NeurIPS 2022)"
arxiv: "2110.03135"
summary: "Shows that adversarially perturbed training examples labeled with their clean labels carry implicit label noise, lower-bounds it, and relates it to robust overfitting."
review: draft
---

## What it shows

- Argues that adversarial perturbation distorts the true label distribution of an input while standard adversarial training keeps the clean label, which makes the adversarially augmented training set contain label noise (Section 1 and Section 4).
- Proves a lower bound on the label noise in an adversarially augmented training set in terms of the perturbation radius, the Hessian of the model output and the data quality for an ideal probabilistic classifier (Section 4.1, Theorem 4.3), and a lower bound in terms of the perturbation radius, the Hessian and the classifier's predictive probability and approximation error for a realistic classifier (Section 4.2, Theorem 4.5).
- Reports that robust overfitting is the early part of an epoch-wise double descent in adversarial training: on CIFAR-10 with Wide ResNets and a fixed learning rate, a large model's robust test error rises and then decreases again after many epochs, a medium model shows only the rise, and a small model decreases monotonically (Section 1 and Figure 2).
- Reports experiments showing that robust overfitting depends on the perturbation radius and on the data quality, and that standard training on a fixed adversarially augmented training set can also overfit (Section 4, Figures 3 and 5).
- Proposes calibrating the labels of adversarial examples with temperature scaling and interpolation, and reports that it mitigates robust overfitting (Section 5).

## Limits

The label-noise theory is stated for the true or a realistic probabilistic classifier under smoothness and local Lipschitz assumptions, and its lower bound includes a Hessian-dependent factor that is not measured for deep networks. The link from label noise to the onset epoch of robust overfitting is an explanation from a bias-variance view and experiments rather than a prediction rule. The experiments use convolutional networks on image classification datasets.
