---
type: paper
title: "Nonlinear spiked covariance matrices and signal propagation in deep neural networks"
authors: [Zhichao Wang, Denny Wu, Zhou Fan]
year: 2024
venue: "Proceedings of Thirty Seventh Conference on Learning Theory (COLT 2024), PMLR 247: 4891-4957"
arxiv: "2402.10127"
summary: Characterizes the spike eigenvalues and eigenvectors of nonlinear spiked covariance matrices, including the conjugate kernel, and verifies the predicted spike and label alignment after fixed first-layer gradient steps.
review: draft
---

## What it shows

- Studies a general nonlinear spiked covariance model with arbitrary entrywise nonlinearity and proves a deterministic equivalent for the resolvent, a Baik–Ben Arous–Péché-type transition, and asymptotic limits for spike eigenvalues and eigenvector alignments (Section 2.1 and Section 3).
- Applies the general result to conjugate kernels of deep random fully connected networks with spiked input data and characterizes how the input spikes and their alignments propagate through depth (Section 2.1, Theorems 3 and 4, Corollary 4).
- For a two-layer network whose first-layer weights take a fixed number of gradient-descent steps at fixed learning rates, with the second-layer weights fixed at initialization, derives a spike approximation of the trained weight matrix and proves that the conjugate kernel on independent test data has one spike above a phase-transition threshold; in that case it gives the almost-sure limits of the largest eigenvalue and of the overlap between its leading eigenvector and the test labels (Section 2.2, Theorem 5).
- States that Theorem 5 is an affirmative verification of Conjecture 4 of [[ba2022highdimensional]] and illustrates the predicted spike location and label alignment in Figure 3.

## Limits

- The theorem holds in the proportional regime with isotropic Gaussian inputs, a single-index teacher with a deterministic unit direction and Gaussian label noise, a smooth activation and a smooth target link satisfying normalization and second-derivative conditions, and Gaussian initializations of both layers (Assumption 4).
- The theorem characterizes the spike eigenvalue and the alignment of its leading eigenvector with the test labels. It does not prove that all singular values of the trained feature matrix agree with the Gaussian equivalent model, nor that the rest of the spectrum matches it, as the conjecture of [[ba2022highdimensional]] asks.
- The number of first-layer gradient steps and the learning rates are fixed independently of the sample size, dimension and width (Assumption 4(e)); the first-layer weights are trained on one sample and the conjugate kernel is evaluated on an independent test copy of the data.
