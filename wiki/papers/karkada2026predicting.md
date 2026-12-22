---
type: paper
title: "Predicting Kernel Regression Learning Curves from Only Raw Data Statistics"
authors: [Dhruva Karkada, Joseph Turnbull, Yuxi Liu, James B. Simon]
year: 2026
venue: "International Conference on Learning Representations (ICLR) 2026"
arxiv: "2510.14878"
doi:
summary: "Predicts the learning curves of kernel regression on images from the covariance of the data and the Hermite coefficients of the target, and reports a learning-time law for networks on single Hermite polynomials."
review: draft
---

## What it shows

- **Theorems 1 and 2**: for Gaussian inputs, the eigenvalues and eigenfunctions of a wide Gaussian kernel, and of a dot-product kernel whose coefficients fall fast with the degree, approach products of input variances and Hermite polynomials of the principal components ([[A rotation-invariant kernel with fast-decaying coefficients has Hermite eigenfunctions on Gaussian data]]).
- **Sections 4 and 5**: the same formula describes kernels on images of CIFAR-5m, SVHN and ImageNet-32 well enough to predict their learning curves from the covariance and the Hermite coefficients of the target ([[Learning curves of kernel regression on image data follow from the covariance and a Hermite decomposition of the target]]).
- **Section 6**: a network in the feature-learning regime, trained on one Hermite polynomial at a time, needs a number of steps that follows a line of slope $-1/2$ in the eigenvalue of the polynomial. No fit of the slope is reported ([[The time a network needs to learn one Hermite polynomial follows the inverse square root of its kernel eigenvalue]]).

## Limits

- The theorems hold in a limit in which the kernel is almost constant, at a fixed covariance. The prediction on images "comes with no formal guarantees" (Appendix F).
- The formula fails for narrow kernels, for some kernels on inputs of low effective dimension, and for data with principal components far from Gaussian, such as MNIST and a tabular data set (Section 4.2 and Appendix E).
- The coefficients of the target are measured on many labelled images.
- For networks there is no derivation. The slope changes with the richness of the parametrization (Fig. 21), and each run has one target.
