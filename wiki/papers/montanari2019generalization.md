---
type: paper
title: "The generalization error of max-margin linear classifiers: Benign overfitting and high dimensional asymptotics in the overparametrized regime"
authors: [Andrea Montanari, Feng Ruan, Youngtak Sohn, Jun Yan]
year: 2025
venue: "The Annals of Statistics 53(2), 822–853"
arxiv: "1911.01544"
doi: 10.1214/25-AOS2489
summary: Computes the precise asymptotic maximum margin and generalization error of the maximum-margin linear classifier for Gaussian high-dimensional data in the proportional overparameterized regime.
review: draft
---

## What it shows

- Considers i.i.d. Gaussian features with a sequence of covariance matrices and binary labels whose probability depends on a projection of the features on a signal vector, under proportional asymptotics with the feature dimension and sample count growing in proportion.
- Proves a sharp phase transition in the dimension-to-sample ratio for linear separability of the data and, above the transition, characterizes the asymptotic maximum margin and the generalization error of the maximum-margin classifier (Theorem 3).
- Derives the predictions through a Gaussian min-max comparison (Section 6 and appendices) and states sufficient conditions for benign overfitting and an application to random one-layer feature maps.

## Limits

The features are Gaussian and the label probability is a continuous single-index function of the projection; the covariance and signal sequences must satisfy the eigenvalue and alignment assumptions (Assumptions 1 and 2), and the asymptotic statements hold in the proportional limit. The paper's Gaussian analysis is put forward as a stylized model, with universality arguments mentioned for some nonlinear feature maps.
