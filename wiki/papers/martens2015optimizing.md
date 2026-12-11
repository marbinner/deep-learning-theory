---
type: paper
title: "Optimizing Neural Networks with Kronecker-factored Approximate Curvature"
authors: [James Martens, Roger Grosse]
year: 2015
venue: "Proceedings of the 32nd International Conference on Machine Learning, PMLR 37:2408-2417"
arxiv: "1503.05671"
summary: Introduces K-FAC, a block-wise Kronecker-factored approximation to the Fisher information matrix whose inverse is cheap enough to use as a natural-gradient preconditioner for deep networks.
review: draft
---

## What it shows

- Defines the natural gradient as the Fisher-inverse preconditioned gradient and reviews its relation to the generalized Gauss–Newton matrix (Section 2.2).
- Approximates each block of the Fisher, corresponding to the weights of one layer, as the Kronecker product of the second moment of the layer inputs and the second moment of the back-propagated derivatives, Equation (1) (Section 3).
- Interprets the approximation as assuming independence between products of layer activities and products of unit derivatives, and bounds its error by cumulants of order three and higher, which vanish for jointly Gaussian variables (Section 3.1, Equations (2)–(4)).
- Further approximates the inverse of the Kronecker-factored Fisher as block-diagonal or block-tridiagonal, which makes the natural-gradient step computable without forming or inverting the full matrix (Section 4).
- Reports on the three deep-autoencoder benchmarks of [[hinton2006reducing|Hinton and Salakhutdinov]] (MNIST, CURVES and FACES) that K-FAC with momentum and an increasing mini-batch schedule had a per-iteration rate of progress orders of magnitude higher than a tuned SGD with momentum, and a higher per-second rate despite its more expensive iterations (Section 13, Figures 10 and 11).
- Reports that without its momentum technique K-FAC was not significantly faster than the baseline, and that the block-tridiagonal inverse typically gave a 25% to 40% larger per-iteration progress than the block-diagonal one (Section 13).
- Proves that K-FAC is invariant to certain reparameterizations of the network, including whitening of the layer inputs (Section 10, Theorem 1 and Corollaries 2 and 3).

## Limits

- The Kronecker factorization is an approximation that the paper says is unlikely to become exact under any realistic assumptions, and it gives no bound on the error of the resulting natural-gradient step.
- The experiments in Section 13 are three autoencoder optimization problems on a single GPU; the paper also reports a small MNIST classification demonstration in Figure 2 (a standard feedforward network trained with K-FAC for 7 iterations), but no image-classification benchmark comparison, no recurrent or convolutional architecture, and no experimental comparison with Hessian-free optimization.
- The speed advantage depends on the momentum technique and on an exponentially increasing mini-batch size, so it is not a statement about K-FAC with a fixed small batch and plain stochastic gradients.
