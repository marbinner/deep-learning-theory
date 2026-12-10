---
type: paper
title: "Stabilizing Equilibrium Models by Jacobian Regularization"
authors: ["Shaojie Bai", "Vladlen Koltun", "J. Zico Kolter"]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning (ICML 2021), PMLR 139:554-565"
arxiv: "2106.14342"
summary: "Proposes a Jacobian regularizer for deep equilibrium models that bounds the spectral radius of the equilibrium layer by its Frobenius norm and reports faster, more stable training on WikiText-103, CIFAR-10 and ImageNet."
review: draft
---

## What it shows

- Describes the growing instability of DEQ training: the number of function evaluations needed to reach a fixed-point tolerance grows during training, together with the Jacobian norm at the equilibrium (Section 3.1, Figure 1).
- Proposes to add a Monte-Carlo estimate of the squared Frobenius norm of the layer Jacobian at the equilibrium to the training loss, justified by the fact that the spectral radius of a matrix is at most its Frobenius norm (Section 4.2, Eq. (4)).
- Reports on WikiText-103 that Jacobian regularization reduces the number of function evaluations at inference from 30 to 12 and training time from $3.1\times$ to $1.5\times$ that of a Transformer-XL, at a test perplexity of 24.9 against 24.0 for the unregularized DEQ (Section 5.2, Table 1).
- Reports on CIFAR-10 and ImageNet that regularized multiscale DEQs reach competitive accuracy with fewer function evaluations than their unregularized counterparts (Section 5.3, Table 2).

## Limits

The paper says the regularization "does not fundamentally solve the growing instability problem, but only empirically alleviates it" (Section 5.5). Its acceleration depends on the architecture: the reduction in function evaluations is smaller on ImageNet than on CIFAR-10, which the paper attributes to the receptive field of the convolutional layer (Section 5.5). The paper reports a small loss of accuracy in several regularized models.
