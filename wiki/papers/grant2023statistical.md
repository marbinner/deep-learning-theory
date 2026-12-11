---
type: paper
title: "Statistical physics, Bayesian inference and neural information processing"
authors: [Erin Grant, Sandra Nestler, Berfin Şimşek, Sara Solla]
year: 2023
venue: "arXiv preprint"
arxiv: "2309.17006"
summary: "Les Houches lecture notes on the Gibbs description of learning: the ensemble of trained networks, its partition function, and the learning and generalization errors as its thermodynamic derivatives."
review: draft
---

## What it shows

- The ensemble description of learning: a prior density over the weights, a survival probability that decays exponentially in the training error, and the effective volume of the configuration space compatible with the data, which is the partition function of the ensemble (Section I.3).
- The Gibbs distribution of the trained networks, with the inverse temperature in the role of the noise control parameter and the training error in the role of the energy; the distribution is the Bayesian posterior, and the notes give the correspondence between the prior, posterior, likelihood and evidence of Bayes and the objects of the Gibbs ensemble (Sections I.3.3 and I.4).
- The derivation of the exponential form of the likelihood from the requirement that minimizing the training error and maximizing the likelihood agree (Sections I.4 and I.6).
- The thermodynamic derivatives: the learning error is minus the derivative of the averaged logarithm of the partition function with respect to the inverse temperature, divided by the number of examples, and the generalization error is minus its derivative with respect to the sample size, divided by the inverse temperature, plus the logarithm of the per-example normalization constant divided by the inverse temperature (Section I.4.1, Eqs. (47) and (48)).
- A worked linear map with Gaussian inputs, Gaussian weights and Gaussian label noise, for which the averaged logarithm of the partition function is computed in closed form and the two errors are read off it; the generalization error is non-monotonic in the inverse temperature, falling and then rising as the temperature goes below the level of the noise in the data (Section I.5).
- The use of generalized linear models for neural population activity, and linear and nonlinear dimensionality reduction, in the later lectures (Lectures 2 and 3).

## Limits

- The notes are lecture notes: they derive and illustrate, and they state the closed form of Section I.5 as a result of an earlier paper, asymptotic in a large number of examples and for a large weight scale.
- The thermodynamics is that of the ensemble of networks, and the notes say that the distribution arises without invoking an algorithm that explores the configuration space; which configurations a training run visits is not the subject of Lecture 1 (Section I.3.3).
- The examples are synthetic: Gaussian inputs, a linear map, a Gaussian noise model, a Gaussian prior over the weights with a large weight scale, and a fixed true weight vector (Section I.5).
- The later lectures concern models of neural recordings and dimensionality reduction, not the statistical mechanics of learning, and this page takes nothing from them.