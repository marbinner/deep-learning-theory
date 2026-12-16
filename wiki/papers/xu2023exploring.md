---
type: paper
title: "Exploring and Exploiting Decision Boundary Dynamics for Adversarial Robustness"
authors: [Yuancheng Xu, Yanchao Sun, Micah Goldblum, Tom Goldstein, Furong Huang]
year: 2023
venue: "International Conference on Learning Representations (ICLR 2023)"
arxiv: "2302.03015"
summary: "Defines each example's margin as its distance to the decision boundary and finds that adversarial training moves the boundary closer to many vulnerable training examples."
review: draft
---

## What it shows

- Defines the margin of a correctly classified input as its $\ell_p$ distance to the class decision boundary, distinguishes it from the logit margin, and defines the speed of the decision boundary relative to example $i$ as the time derivative of its margin (Sections 3 and 4.1, Definitions 1 and 2).
- Derives a closed-form expression for that speed in terms of the gradient of the logit margin at the closest boundary point and the parameter update (Section 4.1, Proposition 3).
- Trains a ResNet-18 with group normalization on CIFAR-10 by regular adversarial training against a ten-step $\ell_\infty$ projected gradient descent adversary of radius $8/255$, from a naturally pretrained model and from a partially adversarially trained model, and computes margins and speeds for one adversarial-training iteration on a training batch. Among correctly classified points whose margin is below $8/255$, $28.8\%$ and $29.4\%$ have negative speed on the two models (Section 4.2, Figure 3).
- Reports that the decision boundary moves towards a substantial proportion of vulnerable training points, decreasing their margins even though the update was computed on them, and proposes Dynamics-Aware Robust Training (DyART) to prioritize increasing small margins (Sections 4.2 and 5).

## Limits

The Section 4.2 margin and speed measurements are for one batch and one adversarial-training iteration from two pretrained checkpoints; Appendix D.4 additionally computes the proportion of negative speed among points with margin below $8/255$ at each iteration throughout a training run of adversarial training or DyART (Appendix D.4 and Figure 6). The paper does not test whether margin decreases or this proportion predict the onset of robust overfitting, leaving the connection to robust overfitting for future research (Appendix D.4). The main experiments use WRN-28-10 on CIFAR-10 and pre-activation ResNet-18 on Tiny-ImageNet, with batch normalization in Section 6.1 and group normalization in Appendix D.2; the margin and speed measurements of Sections 4 and 6.2 use ResNet-18 with group normalization on CIFAR-10. DyART is given as a training method; the negative-speed proportion is compared with accuracy in Appendix D.4, but the connection to robust overfitting is left for future research.
