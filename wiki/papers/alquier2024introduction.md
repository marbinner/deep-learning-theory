---
type: paper
title: "User-friendly Introduction to PAC-Bayes Bounds"
authors: [Pierre Alquier]
year: 2024
venue: "Foundations and Trends in Machine Learning, vol. 17, no. 2, pp. 174--303"
arxiv: "2110.11216"
doi: 10.1561/2200000100
summary: "A tutorial introduction to PAC-Bayes bounds: the elementary bound uniform in the posterior, the Gibbs posterior that minimizes it, the tighter Seeger-style bounds, and mutual information bounds as PAC-Bayes bounds optimized over the prior."
review: draft
---

## What it shows

- States an elementary PAC-Bayes bound that holds uniformly over every posterior on the parameter space, with high probability over the training sample, in terms of the expected risk of the posterior, its expected empirical risk, the Kullback–Leibler divergence of the posterior from a prior, the sample size, and the bound on the loss; the loss is assumed bounded and the observations i.i.d. (Theorem 2.1.1).
- Shows that the right-hand side of that bound is minimized, over the posteriors, by the Gibbs posterior, the prior tilted by the negative expected empirical risk, so that the bound can be read as a worst case over data-dependent distributions rather than over a fixed hypothesis class (Section 2.1.2).
- Surveys the tighter "Seeger-style" bounds, obtained by bounding a Kullback–Leibler divergence rather than the risk difference, and an explicit form derived from them that falls to a $1/n$ rate when the expected empirical risk of the posterior is zero (Theorem 3.2.3, Section 3.2.3).
- Describes the application of PAC-Bayes bounds to deep networks by Dziugaite and Roy as the first non-vacuous numerical generalization bounds for deep networks on MNIST, obtained by constraining the posterior to be Gaussian, minimizing the bound by stochastic gradient descent, and using a data-dependent prior (Section 3.3.1).
- Notes that mutual information bounds can be seen as PAC-Bayes bounds optimized with respect to the prior, and that the prior minimizing a PAC-Bayes bound is the one that turns the Kullback–Leibler term into the mutual information between the parameters and the sample (Section 6.6.2).

## Limits

- The elementary bound and most of the bounds surveyed assume a bounded loss and i.i.d. observations; the tutorial sets out in its Section 5 the extensions to unbounded losses and to dependent data, which are beyond the introduction.
- Mutual information bounds, although they are PAC-Bayes bounds optimized over the prior, cannot be computed in practice because the mutual information depends on the unknown distribution of the sample (Section 6.6.2).
- The tutorial is an introduction and does not prove the deepest results it surveys; it points to the original papers and to later work, such as conditional PAC-Bayes bounds, for those.
