---
type: paper
title: "Generalization error of random features and kernel methods: hypercontractivity and kernel matrix concentration"
authors: [Song Mei, Theodor Misiakiewicz, Andrea Montanari]
year: 2022
venue: Applied and Computational Harmonic Analysis 59, 3–84
doi: 10.1016/j.acha.2021.12.003
arxiv: "2101.10588"
summary: Proves that random features ridge regression on the sphere or the hypercube has the test error of fitting a polynomial whose degree is set by the smaller of the number of samples and the number of features.
review: draft
---

## What it shows

- For random features ridge regression, with a feature map that satisfies a concentration property and a spectral gap at the levels of the sample size $n$ and the number of features (Assumptions 1 and 2), the test error is that of projecting the target onto the top eigenfunctions of the kernel, with as many eigenfunctions as the smaller of the two sizes resolves (Theorem 1).
- On the sphere and the hypercube, with inner-product features, this becomes: the fit learns the polynomial part of the target up to the degree that the smaller of $n$ and the number of features resolves ([[Random features ridge regression fits the polynomials of the degree that the smaller of the sample size and the width resolves]], Theorem 2). Features beyond a small power more than the sample size do not change the error.
- For kernel ridge regression under similar conditions, a lower bound for every kernel method and the matching error of kernel ridge regression (Theorems 3 and 4), with the number of eigenfunctions set by the sample size.

## Limits

- The results are asymptotic in the dimension, with the sizes polynomial in it and not near an integer power of it, and with the sample size and the number of features a power of the dimension apart; the interpolation threshold, where the two are close, is left out.
- The theorems assume label noise of positive variance and an activation whose low-degree Hermite coefficients do not vanish, which the unshifted ReLU violates.
- The first layer is random and fixed: the model learns no features.
