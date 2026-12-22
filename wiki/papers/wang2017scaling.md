---
type: paper
title: "Scaling Limit: Exact and Tractable Analysis of Online Learning Algorithms with Applications to Regularized Regression and PCA"
authors: [Chuang Wang, Jonathan Mattingly, Yue M. Lu]
year: 2017
venue: "arXiv preprint"
arxiv: "1712.04332"
summary: Derives the limit, as the dimension grows, of the joint empirical distribution of weights and target for online regression and online principal component analysis, from the exchangeability of the updates.
review: draft
---

## What it shows

- Online regularized linear regression and online regularized principal component analysis, with independent and identically distributed covariate entries, are Markov chains whose transition law is unchanged when the coordinates are permuted (Section III-A).
- For such a chain, the empirical distribution of the coordinates is itself a Markov chain, at every finite dimension (Lemma 5 in Appendix A).
- As the dimension grows, with a number of steps proportional to the dimension, this empirical distribution converges to a deterministic path that solves a nonlinear partial differential equation, for online regularized regression (Theorem 1), for online regularized principal component analysis (Theorem 2) and for a general family of exchangeable chains (Theorem 3).
- In the limit each coordinate moves as if it solved a scalar problem of its own by stochastic gradient descent (Section III-B).

## Limits

One weight vector is trained, with a new sample at every step. The limits cover a number of steps that is a fixed multiple of the dimension. The proof for regression needs a Lipschitz derivative of the regularizer, although the simulations also agree for the subgradient of an absolute value (footnote 2). The proof for principal component analysis is not given in full: the paper says that the assumptions of Theorem 3 can be checked in a similar way and that the details will be reported elsewhere.
