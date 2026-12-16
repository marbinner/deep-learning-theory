---
type: paper
title: "Balance, Imbalance, and Rebalance: Understanding Robust Overfitting from a Minimax Game Perspective"
authors: [Yifei Wang, Liangchen Li, Jiansheng Yang, Zhouchen Lin, Yisen Wang]
year: 2023
venue: "Conference on Neural Information Processing Systems (NeurIPS 2023)"
arxiv: "2310.19360"
summary: "Explains robust overfitting as an imbalance between the trainer and the attacker caused by learning-rate decay, and reports that robust overfitting starts immediately whenever the learning rate is decayed and not at all without decay."
review: draft
---

## What it shows

- Reports from a controlled experiment on CIFAR-10 with vanilla PGD adversarial training that when no learning-rate decay is performed, robust overfitting does not occur until the end of training, and that whenever the learning rate is decayed, robust overfitting happens immediately (Section 1 and Figure 1(c)).
- Interprets the process as a dynamic minimax game between the trainer and the attacker: without decay the trainer cannot memorize the non-robust features carried by adversarial examples, whereas a smaller learning rate gives the trainer stronger local fitting ability, so it memorizes adversarial non-robust features and opens easy shortcuts for the test-time attacker (Sections 3.1 and 3.2).
- Reports that a stronger learning-rate decay factor monotonically increases the degree of robust overfitting, and that varying the attack strength produces an inverted U-shaped degree of robust overfitting, peaking near a perturbation radius of $10/255$ (Section 3.3, Figure 5).
- Proposes two versions, ReBAT, which combines the BoAT trainer regularization with a smaller learning-rate decay factor, and ReBAT++, which also strengthens the attacker after decay, and reports that they reduce robust overfitting on CIFAR-10, CIFAR-100 and Tiny-ImageNet (Sections 4 and 5).

## Limits

The explanation is given through feature-learning arguments and verification experiments rather than a theorem, and the notion of non-robust features is operationalized through the model's behavior on crafted examples. The central controlled experiment varies the learning-rate schedule of one adversarially trained convolutional network on CIFAR-10; the paper does not track the margin of individual training examples.
