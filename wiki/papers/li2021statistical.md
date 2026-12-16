---
type: paper
title: "Statistical Mechanics of Deep Linear Neural Networks: The Back-Propagating Kernel Renormalization"
authors: [Qianyi Li, Haim Sompolinsky]
year: 2021
venue: "Physical Review X 11, 031059"
arxiv: "2012.04030"
doi: 10.1103/PhysRevX.11.031059
summary: Solves Bayesian learning in deep linear networks in the limit where width, input dimension and sample size grow together, integrating the weights layer by layer and renormalizing each layer's kernel by an order parameter.
review: draft
---

## What it shows

- Introduces the back-propagating kernel renormalization: the partition function of a deep linear network with a Gaussian prior and a quadratic cost is computed by integrating one weight matrix at a time, from the readout backwards, and each integration renormalizes the kernel of the layer below by a scalar order parameter (Section II).
- The order parameter of each layer solves a mean-field equation that depends on the training set through the layer's mean squared readout, the squared mean of the output weights that read the target labels directly from that layer (Eqs. (7), (10), (11) and (13)).
- The results are exact in the thermodynamic limit in which the width, the input dimension and the number of samples grow together, with the ratio of samples to width and the ratio of samples to input dimensions fixed, and make no assumption about the statistics of the inputs or the targets (Section II.1).
- The weight-averaged kernel of a hidden layer equals the Gaussian process kernel to leading order in the width, and differs from it at order one over the width by a term proportional to the output similarity matrix, whose relative strength grows with depth (Section V.1, Eqs. (49) and (50)).
- Extends the calculation to multiple outputs, to finite temperature and, heuristically, to deep ReLU networks (Sections IV and VI).

## Limits

- The exact part is for deep linear networks; the extension to ReLU networks is presented as a heuristic approximation.
- The zero-temperature theory requires the hidden-layer kernel matrices to be of full rank, which holds for wide networks whose width exceeds the sample size, and it requires the input Gram matrix to be of full rank, which holds when the sample size is below the input dimension.
- The predictions are for the equilibrium Gibbs distribution, that is, for the Bayesian posterior; they are not statements about a network trained by gradient descent.