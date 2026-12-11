---
type: paper
title: "On the Stability of Iterative Retraining of Generative Models on their own Data"
authors: ["Quentin Bertrand", "Avishek Joey Bose", "Alexandre Duplessis", "Marco Jiralerspong", "Gauthier Gidel"]
year: 2024
arxiv: "2310.00429"
summary: "Studies iterative retraining on real data mixed with the model's own synthetic samples: the operator contracts toward the maximum-likelihood model when the synthetic fraction is small enough, and finite samples keep the iterates near it."
review: draft
---

## What it shows

- Studies iterative retraining of a generative model on data mixed of real and synthetic samples: each generation is trained on samples from the previous generation's model, mixed with a fraction of real data, and asks whether the process is stable, that is, whether it converges.
- With no statistical error (full access to the data distribution and an infinite sampling budget) the retraining operator has a fixed point, the maximizer of the expected log-likelihood under the data distribution (Equation 7), and Theorem 1 shows that when the fraction of synthetic data and the initial model's error are small enough the operator is a contraction near that fixed point and the parameters converge to it geometrically fast.
- With finite samples, under a generalization bound that vanishes with the sample size, Theorem 2 shows the iterates stay within a neighborhood of the fixed point whose radius is the sum of an optimization error, a statistical error and a geometrically decaying term (Section 3.2).
- For the Gaussian case (its warm-up), Proposition 1 bounds the expected covariance of the recursively fitted Gaussian by a geometric sequence tending to zero, and notes the rate goes to 1 as the sample size goes to infinity (Section 2.2).
- Verifies the theory with normalizing-flow and diffusion-model experiments (OT-CFM, DDPM and EDM) on synthetic toy data, CIFAR-10 and FFHQ-64 (Section 5).

## Limits

- The convergence results are for the idealised process in which each generation is trained exactly on the samples it is given, and the bounds on the neighborhood are in terms of quantities of the paper's analysis, not of a trained network; Theorem 1 is a sufficient condition and is based on infinite samples from the data distribution.
- The fixed point is the maximizer of the expected log-likelihood under the data distribution, which the paper says does not exactly correspond to the data distribution when the model class is limited.
- The experiments are on small images and toy data (8 Gaussians, two moons, CIFAR-10, FFHQ-64); no large language model is trained.