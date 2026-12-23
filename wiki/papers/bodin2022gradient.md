---
type: paper
title: "Gradient flow in the gaussian covariate model: exact solution of learning curves and multiple descent structures"
authors: [Antoine Bodin, Nicolas Macris]
year: 2022
arxiv: "2212.06757"
summary: "Computes the training and test error of linear regression on Gaussian data at every time of gradient flow, and shows that scales in the data can be chosen that give several descents of the test error."
review: draft
---

## What it shows

- **The model.** A linear student learns a linear teacher. Both see linear images of one Gaussian vector. The dimensions and the number of examples tend to infinity at fixed ratios. Random features regression is a special case.
- **The whole time evolution.** The training error and the generalization error at every time of gradient flow follow from the solution of a system of equations (Section 2).
- **Many descents by design (Section 3.2).** The features of the student have $p$ different scales. If the ratio of the scales is large, the error at the end of training has peaks at the multiples of $1/p$ of the ratio of dimension to examples. So any number of descents can be made. With several scales the test error can also have several peaks as a function of time. The authors show examples of this in figures.
- **Real data.** The formulas agree with gradient descent of linear regression on MNIST (Section 3.4).

## Limits

- A curve with any prescribed shape is not constructed, neither in time nor in the number of features. The model is linear.
- The authors call one step of their derivation, with the Dyson Brownian motion, not rigorous.
- What is said here was read in version 2 on arXiv, of December 2022: Sections 1 and 3. The appendix was not read.
