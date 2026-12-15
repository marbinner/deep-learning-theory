---
type: paper
title: "How Good is the Bayes Posterior in Deep Neural Networks Really?"
authors: [Florian Wenzel, Kevin Roth, Bastiaan S. Veeling, Jakub Świątkowski, Linh Tran, Stephan Mandt, Jasper Snoek, Tim Salimans, Rodolphe Jenatton, Sebastian Nowozin]
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning (ICML 2020), PMLR 119:10248–10259"
arxiv: "2002.02405"
summary: "Reports that tempering the posterior of Bayesian neural networks by a temperature below one improves predictive performance on CIFAR-10 and IMDb, and examines the prior, likelihood and inference as possible causes."
review: draft
---

## What it shows

- On CIFAR-10 with a ResNet-20 and on IMDb with a CNN-LSTM, posterior samples from stochastic gradient Markov chain Monte Carlo at a temperature below one have better test accuracy and cross-entropy than at temperature one; on CIFAR-10 the gain persists down to a temperature of $10^{-4}$, and on IMDb the best temperature is between $0.01$ and $0.2$ (Sections 2.1 and 2.2).
- The cold posterior also improves the Brier score and expected calibration error on CIFAR-10 (Appendix G).
- The SG-MCMC simulations pass kinetic and configurational temperature diagnostics; on a small multilayer perceptron trained on data generated from its prior, SG-MCMC and full-batch Hamiltonian Monte Carlo agree and both are best at temperature one (Section 4 and Appendix J).
- The standard normal prior $\mathcal{N}(0,I)$ produces prior draws whose class predictions are concentrated on the same classes for all inputs; the cold posterior effect remains for all Gaussian prior variances tried, for He-scaled priors, and becomes stronger as the capacity of an MLP on CIFAR-10 grows (Section 5.2 and Appendix L).
- For the ResNet-20 on CIFAR-10 with data augmentation and batch normalization replaced by filter response normalization the effect is much weaker and called slightly inconclusive, while the CNN-LSTM on IMDb already has a clean likelihood and still shows it (Section 5.1 and Appendix K.4).
- Changing the minibatch size leaves a temperature below one optimal for both models (Section 4.3).

## Limits

- The paper does not identify a cause of the cold posterior effect; it concludes that the prior is implicated but that no simple scaling fix works.
- The Hamiltonian Monte Carlo comparison is on a small MLP and synthetic data drawn from the prior, not on the ResNet or CNN-LSTM.
- The clean-likelihood ResNet experiment is reported as slightly inconclusive; later work attributes much of the effect in these experiments to data augmentation ([[izmailov2021what]]).
