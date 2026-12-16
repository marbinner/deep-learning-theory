---
type: paper
title: "On Finite-Sample Identifiability of Contrastive Learning-Based Nonlinear Independent Component Analysis"
authors: [Qi Lyu, Xiao Fu]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning (ICML 2022)"
arxiv: "2206.06593"
summary: Gives a finite-sample identifiability bound for generalized-contrastive-learning nonlinear ICA with a neural network function class, including an approximation-error term and a trade-off between expressiveness and complexity.
review: draft
---

## What it shows

- Studies nonlinear ICA where latent components are statistically independent conditioned on an observed auxiliary variable and the mixing function is smooth and invertible, using a logistic regression discriminator trained on finite samples (Sections 2 and 3).
- With a neural network function class, bounded network norms and bounded observations, bounds the Rademacher complexity and the expected error between the empirical and population optimal discriminators at a rate of order the inverse square root of the sample size, plus approximation error (Lemmas 3.3, 3.4 and 3.7).
- Bounds the vector of second-order cross-derivatives, which quantifies failure to separate latent components, by a term that shrinks with sample size when the number of samples grows, under fourth-order differentiability of the learned discriminator and a bound on the fourth derivatives of its difference from the population discriminator (Theorem 3.8).
- Shows a trade-off between the complexity and expressiveness of the function learner: for a fixed sample size, a more expressive network has smaller approximation error but larger statistical error (Section 3, Theorem 3.8 and experiments).
- Numerical experiments on synthetic time-contrastive and multiview-contrastive data and on EEG data exhibit the predicted rise and fall of separation quality with network width (Section 5).

## Limits

- The result concerns recovery of independent latent components in the nonlinear ICA model with auxiliary variables and contrastive learning, not agreement between two arbitrary supervised encoders on unseen inputs.
- It assumes a specific neural network parameterization with bounded norm, bounded observations, an invertible learned unmixing map, fourth-order differentiability and an explicit approximation-error parameter; the bound is in terms of the second derivatives of the learned nonlinear map rather than a direct distance between two encoders.
- The theorem gives a bound in probability for the empirical minimizer and does not address gradient-based optimization of the non-convex empirical objective.
