---
type: paper
title: "Rethinking Parameter Counting in Deep Models: Effective Dimensionality Revisited"
authors: [Wesley J. Maddox, Gregory Benton, Andrew Gordon Wilson]
year: 2020
venue: "arXiv preprint arXiv:2003.02139"
arxiv: "2003.02139"
summary: Argues that the effective dimensionality of the Hessian of the loss measures how many parameter directions the data have determined, and shows empirically that it tracks generalization in ResNets and CNNs on CIFAR-100.
review: draft
---

## What it shows

- Defines the effective dimensionality of a symmetric matrix — the sum of its eigenvalues over eigenvalue plus a positive regularization constant (Definition 2.2, from MacKay 1992a) — and uses the eigenspectrum of the Hessian of the loss to measure how many parameter directions the data have determined.
- For Bayesian linear models with an isotropic prior and $n < k$ observations, the posterior distribution has a $k - n$ dimensional subspace in which its variance is identical to the prior variance (Theorem 4.1), and the minimal eigenvectors of the Hessian define a $k - n$ dimensional subspace in which parameters can be perturbed without changing the training predictions (Theorem 4.2).
- Empirically, for a fully connected network trained on a 2D Swiss roll and for a convolutional network on CIFAR-10, degenerate directions in parameter space exist: the loss surface is constant in the directions of the minimal Hessian eigenvectors, and perturbations there leave the classifier's predictions on training and test data unchanged (Sections 5.1 and 5.2).
- In ResNet18s of varying width and CNNs of varying width and depth on CIFAR-100 with training loss below 0.1, the effective dimensionality of the Hessian follows the double descent curve and matches the test loss closely, with a higher Pearson correlation to test loss and test error than the PAC-Bayesian sharpness or the path-norm measures (Section 7, Tables 1 and 2); the log path-norm, which the paper introduces for comparing large models, correlates as strongly or more strongly on some columns.
- For models with low training loss, the paper reads low effective dimensionality as better compression of the data, and depth as a mechanism that lowers it where width does not (Sections 5.3 and 6.3).

## Limits

- The deep-network findings are empirical correlations over the trained models tried; the paper's claim that low effective dimensionality means better generalization is a reading of these correlations, not a theorem about networks.
- The Hessian is computed with a 100-step Lanczos approximation to its top eigenvalues, which the authors note biases the estimate of the effective dimensionality (Appendix G).
- The effective dimensionality of the Hessian is not invariant to reparameterization; the paper compares only models of the same parameterization (Section 2.5).
- Theorem 4.1 and Theorem 4.2 are for Bayesian linear and generalized linear models with isotropic priors, not for neural networks.