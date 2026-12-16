---
type: paper
title: "Precise learning curves and higher-order scaling limits for dot-product kernel regression"
authors: [Lechao Xiao, Hong Hu, Theodor Misiakiewicz, Yue M. Lu, Jeffrey Pennington]
year: 2023
venue: "Journal of Statistical Mechanics: Theory and Experiment 2023(11):114005"
arxiv: "2205.14846"
doi: "10.1088/1742-5468/ad01b7"
summary: Proves precise test-error formulas and multiple sample-wise peaks for dot-product kernel regression at polynomial sample scales.
review: draft
---

## What it shows

- For inputs uniform on the unit sphere, the empirical spectral distribution of the spherical-harmonic feature matrix of a fixed degree is Marchenko–Pastur when the number of harmonics of that degree divided by the sample size tends to a positive constant (Theorem 1).
- For dot-product kernels with a nonvanishing low-degree expansion and targets whose coefficients above the critical degree are random and isotropic, the average test error at a polynomial sample scale is given, up to a vanishing term, by an explicit bias and variance in the Marchenko–Pastur transform of the critical degree (Theorem 2).
- Gluing the critical formulas over degrees gives a closed-form sample-wise learning curve, whose variance term for each degree is peaked at the corresponding degeneracy; the learning curve can therefore be non-monotonic near a power of the dimension divided by its factorial for every positive integer degree, producing multiple sample-wise descents in simulations (Corollary 1, Figures 1 and 3, Section 7).
- Extends the analysis to one-hidden-layer convolutional kernels (Section 5), and fits simulations of dot-product and convolutional kernels down to small dimension with strong finite-size corrections (Section 6 and Appendix D).

## Limits

- The asymptotic formulas average the test error over random isotropic high-degree label coefficients; the authors state that proving similar results for a deterministic label function remains an open question (Section 1.1; see also Section 6 for the simulations suggesting pointwise convergence).
- The inputs are uniform on a sphere, and the theory is for fixed-feature kernel ridge regression; extensions to random features and feature learning are named as future directions, and the authors note that the continuous spectra of CIFAR-10 NTKs lack the spectral gaps that produce multiple peaks (Section 7 and Appendix E.3).
- The peaks are not unconditional: their height scales with the effective regularization, and small spectral gaps or large ridge penalties make the learning curve monotone in the examples of Appendix E.2 and Section 6. The paper does not establish pointwise convergence of the learning curve for each fixed label draw, only suggests it from simulations (Section 6).
