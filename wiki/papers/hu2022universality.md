---
type: paper
title: "Universality Laws for High-Dimensional Learning with Random Features"
authors: [Hong Hu, Yue M. Lu]
year: 2023
venue: IEEE Transactions on Information Theory 69(3), 1932–1964
arxiv: "2009.07669"
doi: 10.1109/TIT.2022.3217698
summary: Proves that a non-linear random features model and a linear Gaussian model with matched covariance have the same asymptotic training and generalization error, settling the Gaussian equivalence conjecture.
review: draft
---

## What it shows

- Studies the [[random features model]] with a frozen first layer of random weights, trained on a teacher-student task, by minimizing a convex loss with a strongly convex separable regularizer.
- Proves that its training error and its generalization error converge to the same limits as those of a surrogate linear model in which each feature vector is replaced by a Gaussian vector with the same mean and covariance. The paper calls this the Gaussian equivalence conjecture and says that the proof settles it.
- Gives the limit of the generalization error as an expectation over two standard normal variables, which makes the two models interchangeable for computing learning curves.
- The proof is by Lindeberg's method and a leave-one-out analysis, with a central limit theorem for the projections of the feature vector obtained by Stein's method.

## Limits

The theorem assumes that the activation is odd and has bounded first three derivatives, that the feature matrix has independent Gaussian columns, that the loss is convex with bounded third derivatives, and that the regularizer is strongly convex. The paper says that the oddness of the activation is a limitation of its proof and that the phenomenon is expected for general activations, such as the rectifier, and that its proof does not reach deterministic feature matrices. It gives no rate that is useful at finite size.
