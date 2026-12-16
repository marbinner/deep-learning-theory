---
type: paper
title: "Depth induces scale-averaging in overparameterized linear Bayesian neural networks"
authors: [Jacob A. Zavatone-Veth, Cengiz Pehlevan]
year: 2021
venue: "2021 55th Asilomar Conference on Signals, Systems, and Computers"
arxiv: "2111.11954"
doi: 10.1109/IEEECONF53345.2021.9723137
summary: "Reads inference in a finite deep linear Bayesian network as a data-dependent mixture of Gaussian process predictors indexed by a scale matrix, and recovers the large-width correction of the companion paper from a saddle point."
review: draft
---

## What it shows

- Writes the moment generating function of the posterior predictive of a finite deep linear Bayesian network as an average over a data-dependent scale matrix $L$ of Gaussian process generating functions, so that the mean predictor is an average of Gaussian process mean predictors over a measure reweighted by the labels (Section III-B, Eqs. (10)-(16)).
- Writes the posterior mean of the first hidden layer's feature kernel exactly at any width as the input Gram matrix plus one over the width times an average over the scale measure of a matrix built from the labels and the Gram matrices (Section IV, Eqs. (33)-(35), especially Eq. (34)); at low temperature the averaged matrix tends to the target Gram matrix minus the input Gram matrix times the inverse scale (Eq. (36)).
- Recovers the leading finite-width correction to the average first-layer kernel computed in [[zavatoneveth2022representation]] by evaluating the scale average at its saddle point, in the limit where the widths grow at a fixed sample (Section V-A, Eq. (37)).
- Computes the average kernel in the other limits of the sample, the width and the output dimension, by saddle points of the scale measure: the correction need not vanish when the sample grows relative to the width (Section V-B, Eq. (38)), and in the proportional limit the saddle point solves a continuous algebraic Riccati equation that is the depth-two case of the renormalization equation of [[li2021statistical]] (Section V-C, Eqs. (39)-(41)).

## Limits

- The method is specialized to deep linear networks; the authors say it would not extend easily to nonlinear Bayesian networks (Section VI).
- The asymptotic results rest on saddle-point and Laplace approximations of the scale integral: the authors flag an in principle unjustified naïve Laplace approximation where the output dimension grows with the width (Section V-D), and possible corrections to the saddle point at non-vanishing output-to-width ratio (Section V-C); the mean and reciprocal mean of the low-temperature scale distribution are not known in closed form (Section III-C).
- The paper is a conference paper that connects known results within a unified framework, and its approach is specialized to linear networks and would not extend easily to nonlinear BNNs (Section VI).
