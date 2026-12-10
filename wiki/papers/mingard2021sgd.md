---
type: paper
title: "Is SGD a Bayesian sampler? Well, almost"
authors: [Chris Mingard, Guillermo Valle-Pérez, Joar Skalse, Ard A. Louis]
year: 2021
venue: "Journal of Machine Learning Research, 22(79):1-64"
arxiv: "2006.15191"
summary: Measures the probability that SGD or one of its variants finds each function consistent with a training set, and finds it agrees to first order with the Bayesian posterior over the same functions.
review: draft
---

## What it shows

- Defines the parameter-function map of a model and the prior probability that random parameters compute a given function (Section 2.1, Definition 2.1 and Equation 1).
- Defines the Bayesian posterior over functions for a training set with a 0-1 likelihood, which is proportional to the prior over the functions consistent with the training set (Section 2.2, Equation 2), and the optimiser probability, the measure of the initial parameters that converge to a function (Section 2.3, Equation 3).
- Reports that the optimiser probability correlates remarkably well with the Bayesian posterior for fully connected networks, convolutional networks and LSTMs on MNIST, Fashion-MNIST, IMDb and Ionosphere, and for Adam, Adagrad, Adadelta and RMSprop as well as SGD (Section 1.1, Section 4, Section 5.2).
- Reports that the Bayesian posterior is exponentially biased towards functions of low generalisation error and low complexity, so that the functions that dominate both distributions are a small set of low-error functions (Section 4.1, Figures 1(a)–1(d)).
- Reports that randomising the training labels weakens the bias of the posterior and the agreement with the optimiser (Section 6, Figure 6).
- Gives heuristic arguments for the agreement: the basin of attraction of a function correlates with its basin volume, and a Langevin picture in which the stationary distribution is a Boltzmann distribution whose entropy counts the parameters that compute a function (Section 6).

## Limits

- The comparison is an empirical measurement on the architectures, datasets and optimisers named; it is not a theorem about SGD in general, and the paper says so.
- The Bayesian posterior is estimated with the neural network Gaussian process approximation, exact only in the infinite-width limit, so the finite-width posterior is approximated (Section 3.1.3).
- The functions are distinguished by their labels on a test set of at most 100 inputs, so two functions that differ elsewhere are the same function for the measurement (Section 3.1.1).
- The agreement is to first order on a log scale; the paper reports measurable second-order differences that depend on hyperparameters and the optimiser (Section 5, Section 8).
- The paper can measure the optimiser probability only for functions of low generalisation error, and it conjectures rather than measures the same exponential behaviour over the whole range of error (Section 4.1).
- The paper's own summary is that the inductive bias is primarily in the parameter-function map of the untrained network, and that SGD is not itself the main source of the bias (Section 8); it does not claim that SGD samples the posterior exactly.
