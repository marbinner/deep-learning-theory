---
type: paper
title: "Exact solutions to the nonlinear dynamics of learning in deep linear neural networks"
authors: [Andrew M. Saxe, James L. McClelland, Surya Ganguli]
year: 2014
venue: "International Conference on Learning Representations (ICLR) 2014"
arxiv: "1312.6120"
summary: Solves gradient descent on deep linear networks exactly for a class of initializations, and shows that the singular modes of the data are learned one after another, each at a speed set by its singular value.
review: draft
---

## What it shows

- A three-layer linear network trained by gradient descent on the squared error has nonlinear dynamics in the weights, and with whitened inputs the change of variables to the singular vectors gives one pair of equations per singular mode of the input-output correlation matrix, which become independent systems only on the decoupled initialization of Section 1.3 (Section 1.1, Eqs. (4) and (5), and Section 1.3).
- On a decoupled initialization the strength of each mode follows a scalar equation whose solution is a sigmoid, and the time a mode takes to be learned is inversely proportional to its singular value (Section 1.3).
- Every stable fixed point gives the best rank-$m$ approximation of the input-output correlation matrix, and the only critical points are saddles and global minima (Section 1.2).
- For networks of arbitrary depth with a symmetric decoupled initialization the mode strength obeys a depth-dependent scalar equation; at a fixed learning rate the number of iterations needed to learn a mode falls to zero as depth grows, and with the learning rate scaled down with depth the excess learning time over a shallow network stays finite (Section 2 and Appendix B.1).
- On MNIST with linear networks of up to 100 layers, a layer-wise Gaussian initialization gives learning times that grow with depth, while a random orthogonal initialization and greedy unsupervised pretraining give learning times that do not (Section 3, Figure 6A).
- The exact solutions approximate the learning curves of nonlinear networks with tanh activations on the same task (Section 1.3, Figure 3).

## Limits

The exact solutions require whitened inputs and initial weights aligned with the singular vectors of the input-output correlation matrix, so that the modes do not compete; the paper reports that trajectories from small random initial weights approximate the curves but does not solve the general case. Its analysis of the learning rate as a function of depth is an estimate from the largest eigenvalue of the Hessian, not a theorem. The input-output map is linear, so depth adds no expressive power.
