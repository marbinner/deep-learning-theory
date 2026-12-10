---
type: paper
title: "Dynamical mean-field theory for stochastic gradient descent in Gaussian mixture classification"
authors: [Francesca Mignacco, Florent Krzakala, Pierfrancesco Urbani, Lenka Zdeborová]
year: 2021
venue: "Journal of Statistical Mechanics: Theory and Experiment 2021(12), 124008; NeurIPS 2020"
arxiv: "2006.06098"
doi: 10.1088/1742-5468/ac3a80
summary: Derives the dynamical mean-field theory of a single-layer network trained by stochastic gradient descent on a high-dimensional Gaussian mixture, reducing the trajectory to a self-consistent stochastic process for one scalar.
review: draft
---

## What it shows

- Studies a single-layer network on a Gaussian mixture in the limit where the input dimension `d` and the number of samples `n = alpha d` both grow with `alpha` fixed, with a ridge penalty and a generic loss on the margin (Section 2, Eqs. (1) to (6)).
- Defines stochastic gradient flow, the continuous-time limit of persistent SGD, in which each example is used for a random time set by a rate `tau` and a batch fraction `b`; full-batch gradient flow is the case `b = 1` (Section 3, Eq. (10)).
- Derives the dynamical mean-field equations: a scalar `h(t)`, related to the projection of the weights on the noise of a typical pattern, follows a stochastic differential equation driven by a Gaussian noise, and the covariance of that noise, together with the response and correlation kernels, are averages over the same process (Section 4, Eqs. (15), (18) and (19)).
- Gives the training loss, the training accuracy and the generalization error as averages over the self-consistent process, and the correlation and response functions `C(t,t')` and `R(t,t')` of the weights (Section 4, Eqs. (20) to (25)).
- Reports that the solution of these equations matches simulations at `d = 500` and `d = 5000`, and that a smaller batch size acts as an effective regularization that lowers the generalization error at long times (Section 5, Figures 1 to 4).
- States that the DMFT is in general a heuristic method, "amenable to rigorous proof in some cases" (Section 1).

## Limits

- The derivation is a saddle-point argument on a dynamical partition function, not a proof (Section 4; Appendix A).
- The network is a single layer, so nothing is proved about hidden layers; the authors say the analysis can be extended to a small hidden layer and leave it for future work (Section 2).
- The data are a Gaussian mixture of two or three clusters with a fixed structure, not natural data.
- The dynamics studied is stochastic gradient flow, a continuous-time persistent-example limit, not the discrete SGD of practice. The source also gives an SGD-inspired discretization of the DMFT equations, which it says is exact in discrete time provided the weight increments contain no terms of higher order than the step size, and compares it with the simulations (Section 4, Section 5).
