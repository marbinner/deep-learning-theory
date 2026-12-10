---
type: paper
title: "Feature learning in finite-width Bayesian deep linear networks with multiple outputs and convolutional layers"
authors: [Federico Bassetti, Marco Gherardi, Alessandro Ingrosso, Mauro Pastore, Pietro Rotondo]
year: 2025
venue: "Journal of Machine Learning Research 26(88):1-35"
arxiv: "2406.03260"
summary: An exact non-asymptotic representation of the prior and the posterior predictive of finite-width Bayesian deep linear networks, with multiple outputs or convolutional layers, and their feature-learning limits.
review: draft
---

## What it shows

- The prior over the outputs of a deep linear Bayesian network of finite width is a mixture of Gaussians, whose covariance is the neural network Gaussian process kernel reshaped by one random Wishart matrix per hidden layer; this holds at any width and for multiple outputs (Proposition 1) and for convolutional layers (Proposition 5).
- With a Gaussian likelihood the posterior predictive is again a mixture of Gaussians, with the Gaussian process regression formulas applied at the random covariance of each mixture component, and the mixing measure reweighted by the marginal likelihood of the data under each component, whose exponent is the quadratic form of the labels under the inverse of the component's covariance plus the noise covariance, together with the log-determinant of the identity plus the inverse temperature times that covariance (Propositions 6 and 7).
- As the width grows without bound at a fixed sample size the mixing measure concentrates on the identity, so the NNGP limit is recovered, and the large-deviation rate function of the posterior mixing measure does not depend on the data (Proposition 8).
- In the mean-field, feature-learning parametrization the posterior measure over the Wishart matrices concentrates on solutions of a rate function that depends explicitly on the training inputs and labels (Proposition 10).

## Limits

- The exact representation is for deep linear networks only, and the convolutional case is treated for one output, one-dimensional convolutions, periodic boundary conditions and unit stride.
- The mean-field result is described by the authors as exhibiting pathological behaviour in the Bayesian setting, since the prior scale looks like a delta function in the limit; what is computed is the posterior of the random covariance, not the posterior predictive.
- Proposition 10 is a feature-learning infinite-width limit, not a statement about a finite network.