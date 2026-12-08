---
type: paper
title: "A Modern Take on the Bias-Variance Tradeoff in Neural Networks"
authors: [Brady Neal, Sarthak Mittal, Aristide Baratin, Vinayak Tantia, Matthew Scicluna, Simon Lacoste-Julien, Ioannis Mitliagkas]
year: 2019
venue: ICML 2019 Workshop on Identifying and Understanding Deep Learning Phenomena
arxiv: "1810.08591"
summary: Measures bias and variance of fully connected networks as their width grows, and finds that both decrease, contrary to the classical bias-variance trade-off.
review: draft
---

## What it shows

- Recalls the bias-variance decomposition of the expected squared error into noise, squared bias and variance, and separates the variance into a part due to the sampling of the training set and a part due to optimization randomness such as the initialization (Section 3.2 and Eqs. (3) and (4)).
- Measures bias and variance of fully connected networks with one hidden layer on MNIST, SVHN, CIFAR10, a small version of MNIST and a sinusoid regression task. Training sets are resampled by bootstrap, the population average over inputs is replaced by an average over the test set, and 99% bootstrap confidence intervals are reported (Section 4.1).
- Finds that both bias and variance decrease as the width grows on every task studied, including when only 100 training examples are used (Section 4 and Figure 3).
- Finds that the variance due to optimization decreases with width, while the variance due to sampling rises slowly and levels off in the overparameterized regime (Section 4.4 and Figure 2).
- Shows in an overparameterized fixed-design linear model that the variance of the least squares predictor does not grow with the number of parameters: the sampling term scales with the rank of the design matrix and the initialization term with the inverse of the parameter count (Section 5.1.2, Proposition 1).
- Proves under strong assumptions on the learned subspace that the variance due to initialization of a network falls as the inverse of the parameter count (Section 5.2.1, Theorem 1).

## Limits

- The empirical findings concern fully connected networks of the sizes studied, trained with SGD with momentum or, in a control, batch gradient descent or LBFGS; they are not a theorem about all architectures or training procedures.
- Bias is estimated using the labels in place of the unknown conditional mean, which assumes noiseless labels (Section 4.1).
- The theoretical result on the variance due to initialization rests on assumptions about a low-dimensional learned subspace that are not proved for general networks (Section 5.2).
