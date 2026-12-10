---
type: paper
title: "Identifying and attacking the saddle point problem in high-dimensional non-convex optimization"
authors: [Yann N. Dauphin, Razvan Pascanu, Caglar Gulcehre, Kyunghyun Cho, Surya Ganguli, Yoshua Bengio]
year: 2014
arxiv: "1406.2572"
venue: "Advances in Neural Information Processing Systems 27 (NIPS 2014)"
summary: Argues from random-function theory and measurements on small networks that the difficulty of high-dimensional non-convex optimization is the proliferation of saddle points rather than of local minima.
review: draft
---

## What it shows

- Reviews the statistical-physics and random-matrix results that place the [[Critical point|critical points]] of a random error function on a curve in the plane of the error against the fraction of negative Hessian eigenvalues, and reads from it that a critical point of high error is likely to be a saddle and that the number of saddle points grows with the dimension (Section 2, and its Appendix A for the types of critical point).
- Reports that with the critical points found by Newton's method they concentrate on a monotonically increasing curve in the plane of the error against the index fraction, and that the Hessian eigenvalue distribution has a large mode at zero, which the authors read as a plateau around every critical point; the measurement is on a small single-hidden-layer MLP trained on a downsampled MNIST, and on three-layer tanh networks trained with SGD on CIFAR-10 and saved between 10 and 300 epochs (Section 3, Figure 1, and Appendix C for the two setups).
- Shows that near a non-degenerate critical point gradient descent moves in the right direction along every eigen-direction but takes small steps where the absolute eigenvalue is small, while the Newton step moves towards a saddle along its negative directions and so makes the saddle an attractor (Section 4).
- Proposes the saddle-free Newton method, the step $-\nabla \mathcal{L} \, |H|^{-1}$, derived from a generalized trust region whose shape uses the curvature, and reports on small MLPs, on a seven-layer autoencoder on MNIST and on a character-level recurrent network on Penn Treebank that continuing stochastic gradient descent with it leaves plateaus where stochastic gradient descent stalls (Sections 6 to 8).

## Limits

The counting of critical points is a review of results for random Gaussian error functions, not a theorem about a network's loss; the measurements are on small networks, a single-hidden-layer MLP on a downsampled MNIST and three-layer tanh networks on CIFAR-10, and the search for critical points is by Newton's method, so what is found is what that method converges to. The saddle-free Newton step is a heuristic: the paper gives no convergence guarantee for it, and its exact form needs the full Hessian, which the paper replaces by a Lanczos subspace.