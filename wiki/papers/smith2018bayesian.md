---
type: paper
title: "A Bayesian Perspective on Generalization and Stochastic Gradient Descent"
authors: [Samuel L. Smith, Quoc V. Le]
year: 2017
venue: "International Conference on Learning Representations (ICLR) 2018"
arxiv: "1710.06451"
doi: 10.48550/arXiv.1710.06451
summary: Derives the noise scale of SGD, the learning rate times the training set size over the batch size, and argues that the noise drives training towards minima with large Bayesian evidence, which penalizes sharp minima.
review: draft
---

## What it shows

- The Bayesian evidence of a minimum, in the Laplace approximation, is controlled by the value of the cost at the minimum and by the logarithm of the ratio of the curvature to the regularization constant, so it penalizes sharp minima; unlike the curvature itself, the evidence is invariant to a reparameterization that rescales the parameters and the regularization together (Section 2, Equations 8 and 9).
- The paper reports that a small logistic regression on MNIST memorizes random labels while generalizing on informative ones, and that the log evidence ratio evaluated on the training set tracks the test cross-entropy and has its minimum at the same regularization strength (Section 3, Figures 1 and 2).
- On a shallow ReLU network with 800 hidden units on 1000 MNIST images, trained with SGD and momentum 0.9 at a constant learning rate of 1, the test accuracy after 10,000 steps peaks at an intermediate batch size rather than at the smallest or the largest (Section 4, Figure 4).
- Interpreting SGD as a discretization of a stochastic differential equation, the paper identifies the noise scale, which it writes `g`, as $\eta(n/B-1)\approx\eta n/B$, where $\eta$ is the learning rate, $n$ the training set size and $B$ the batch size (Section 5, Equation 13). The batch size that maximizes the test accuracy then scales as the learning rate times the training set size, and with momentum the noise scale gains a factor of one over one minus the momentum coefficient, so the optimal batch size grows as that factor (Section 5 and Appendix D). The paper verifies the two scaling rules on the same shallow network (Figures 5, 6 and 7).
- The paper proposes that the noise of small batches drives the parameters towards minima whose evidence is large, and reads the peak in test accuracy as the trade-off between the depth of a minimum, favoured by the gradient, and its breadth, favoured by the noise (Sections 4 and 6).

## Limits

- The gradient noise of a real minibatch is not isotropic, and the noise scale is derived under a central limit theorem for the minibatch gradient error, which the paper says may fail for heavy-tailed gradient distributions (Appendix C).
- The evidence cannot be computed for a deep network, so the account is tested on a logistic regression and a shallow ReLU network on MNIST; the peak in test accuracy is measured there, not in the deep networks where the generalization gap was reported.
- The equivalence of the noise scale across learning rates and batch sizes holds while the discretization error is small; the paper reports that the peak test accuracy falls once the learning rate is above about 3 (Section 5, Figure 5).
