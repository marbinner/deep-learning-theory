---
type: paper
title: "Groups Don't Move as One: A Bregman Clustering View of Linearized Group Influence"
authors: [Hyunho Choi, Jaeseung Heo, Youngbin Choi, MoonJeong Park, Dongwoo Kim]
year: 2026
venue: arXiv preprint
arxiv: "2610.14809"
summary: Views additive group influence as a Bregman centroid, measures the within-group dispersion it hides, and uses component structure to correct the estimate.
review: draft
---

## What it shows

- Section 2 writes additive group influence with a damped generalized Gauss-Newton matrix and compares it with the parameter response of the proximal Bregman response function (PBRF).
- Theorem 3.1 shows that the linearized group PBRF objective is a Bregman centroid objective whose centroid is the additive group influence estimate; the member-wise response points are the individual scaled responses.
- Section 3.2 defines Bregman information and its target projection, the projected Bregman information, as the dispersion among the member-wise responses that the centroid omits; it is half the variance of the individual linearized influence scores for the target.
- Section 3.3 partitions the group into components whose contributions sum to the additive estimate; Section 4 adds a quadratic curvature correction (E2) and jointly optimizes the component weights (Joint E2) or only within-component curvature (Intra E2).
- Section 5 reports, on a Dogfish logistic regression, an MNIST multilayer perceptron and a CIFAR-10 ResNet9, a positive rank association between projected Bregman information and the squared error of the standard group influence estimate; single-component E2 improves raw $R^2$ over standard group influence, and two-component Joint and Intra E2 improve median raw $R^2$ and Spearman correlation over single-component E2.

## Limits

The Bregman centroid identity is exact for the linearized objective, not for the nonlinear PBRF response. The association between projected Bregman information and approximation error and the gains of the corrected estimators are empirical, measured on the three models and the removal sizes of Section 5, and the paper gives no guarantee for a particular group or model. The reference response is the nonlinear PBRF, not retraining on the reduced training set.
