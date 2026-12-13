---
type: paper
title: "On the Optimization Landscape of Neural Collapse under MSE Loss: Global Optimality with Unconstrained Features"
authors: [Jinxin Zhou, Xiao Li, Tianyu Ding, Chong You, Qing Qu, Zhihui Zhu]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning (ICML 2022), PMLR 162:27179-27202"
arxiv: "2203.01238"
summary: Studies neural collapse under the mean squared error loss with the last-layer features left free, and shows that its global minimizers are neural collapse solutions while every other critical point has a direction of negative curvature.
review: draft
---

## What it shows

- Writes the training objective of a classifier with a linear head as the mean squared error between the output and the one-hot label, averaged over the training examples, with weight decay on all the parameters (Section 2, Eq. (2)), and its variant with the last-layer features free and weight decay on the head, the features and the bias (Section 2.1, Eq. (3)).
- Proves that under the unconstrained feature model with balanced classes, the global minimizers of the vanilla MSE loss always satisfy the variability collapse and the self-duality, and are zero when the product of the two weight-decay parameters is at least `1/(NK)`; the class means form a simplex ETF only when the feature dimension is at least `K-1` and the three weight-decay parameters are chosen as in Eq. (5), and for a smaller feature dimension they are only the best rank-`d` approximation of the simplex ETF (Theorem 3.1).
- Proves that the loss without a bias term is a strict saddle function, and that the loss with a bias term is one when the feature dimension is larger than the number of classes, so that every non-global critical point has a direction of negative curvature (Theorems 3.2 and 3.3).
- Studies a rescaled MSE loss, in which the correct class is weighted more than the others and the target is scaled by a constant, and shows by visualizations of the optimization landscape that the rescaling improves the landscape around the collapse solutions (Section 2.2, Section 3.3, Section 4).
- Reports experiments on practical architectures (ResNet18 on CIFAR10 and on miniImageNet), and shows that with one rescaling factor fixed the other has a positive correlation with the degree of neural collapse and with the training and test performance (Section 4).

## Limits

- The theory is for the unconstrained feature model, in which the last-layer features are free optimization variables; the paper argues this is reasonable for a highly overparameterized network and does not prove it for a real network (Section 2.1).
- The loss is written for multi-class classification with one-hot labels and balanced classes (Section 2); the paper does not treat regression targets or imbalanced classes.
- The paper notes that empirically good performances of the vanilla MSE loss are reported only when the number of classes is small, and that rescaling is often needed for a large number of classes (Section 2.2).