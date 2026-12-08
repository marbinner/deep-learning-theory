---
type: paper
title: "Harmless interpolation of noisy data in regression"
authors: [Vidya Muthukumar, Kailas Vodrahalli, Vignesh Subramanian, Anant Sahai]
year: 2020
venue: IEEE Journal on Selected Areas in Information Theory 1(1), 67–83
arxiv: "1903.09139"
doi: 10.1109/JSAIT.2020.2984716
summary: Shows that every interpolating solution pays at least of order n/m in test error, that Gaussian features attain this order, and that overparameterization can therefore make fitting noise harmless.
review: draft
---

## What it shows

- Gives an exact expression for the test error of the best interpolating solution, the *ideal interpolator*, in a linear model with more features than samples (Theorem 1).
- Lower-bounds the test error of every interpolating solution by order $\sigma^2 n/m$ for Gaussian features, and gives a matching upper bound for the ideal interpolator (Corollaries 1 and 2). Thus the price of interpolation vanishes when the number of features grows faster than the number of samples.
- Explains the mechanism in a Fourier model: many aliased high-frequency features absorb and spread the label noise, at the cost of bleeding some of the signal away from the low-frequency features. Parsimonious interpolators avoid the bleeding but overfit the noise.
- Constructs two-step hybrid interpolators in a sparse linear model that combine signal recovery with harmless noise fitting.

## Limits

The setting is linear regression on fixed features. The ideal interpolator is a lower bound and uses knowledge of the true coefficient vector, so it is not by itself an algorithm. The upper bound is proved for Gaussian features, and for independent sub-Gaussian features in the second part of Corollary 2.
