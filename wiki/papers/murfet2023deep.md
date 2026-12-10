---
type: paper
title: "Deep Learning is Singular, and That's Good"
authors: [Daniel Murfet, Susan Wei, Mingming Gong, Hui Li, Jesse Gell-Redman, Thomas Quella]
year: 2023
venue: "IEEE Transactions on Neural Networks and Learning Systems 34(12): 10473-10486"
arxiv: "2010.11560"
doi: 10.1109/TNNLS.2022.3167409
summary: Explains why neural networks are singular statistical models and defines the real log canonical threshold, the complexity quantity of singular learning theory.
review: draft
---

## What it shows

- Defines a statistical model as regular when the parameter-to-distribution map is one-to-one and the Fisher information matrix is positive definite, and strictly singular otherwise; shows, with a lemma in the appendix, that feedforward rectified networks are strictly singular (Section 3, Appendix A.1).
- Defines the real log canonical threshold of a model-truth-prior triplet as minus the largest pole of its zeta function, the integral of the Kullback-Leibler divergence to the power of a complex variable against the prior (Section 3). It equals half the number of parameters in regular models and is at most half of it in strictly singular models whose truth is realizable.
- Explains the threshold as a volume codimension: near a true parameter the volume of the set of parameters whose Kullback-Leibler divergence is below a tolerance grows with that tolerance raised to the threshold (Section 4).
- States that the correct asymptotic criterion for model selection, in place of the Bayesian information criterion, is the sample loss at a true parameter times the sample size plus the threshold times the logarithm of the sample size (Section 3), and that the average generalization error of the Bayes predictive distribution is the threshold over the sample size (Section 5, Eq. (5.2)).
- Reports an experiment in which the generalization error of several approximations to the Bayes predictive distribution is measured over sample size and the slope of its inverse is read as a learning coefficient (Section 5 and Table 1).

## Limits

The paper is a review and an argument for singular learning theory rather than a new theorem: its results are quoted from Watanabe (2009, 2013). It states that the relation between the threshold and the generalization error is established for the Bayes predictive distribution, that the bound on generalization error of a point estimator involves a different constant, and that rigorous results for approximate Bayesian predictors will require further work (Section 5). Its own experiments are small networks with two or three inputs.
