---
type: paper
title: "High-dimensional learning dynamics of multi-pass Stochastic Gradient Descent in multi-index models"
authors: [Zhou Fan, Leda Wang]
year: 2026
venue: arXiv preprint
arxiv: "2601.21093"
summary: Proves a dynamical mean-field limit, driven by a Poisson process, for SGD that samples small batches many times from one data set of size proportional to the dimension, and compares it with the limit of a diffusion approximation.
review: draft
---

## What it shows

- Studies SGD on a regularized empirical risk with $n$ examples in dimension $d$, where $n/d$ tends to a constant. Labels come from a multi-index model, and the predictor is a multi-index model with a fixed number of directions, for example a narrow two-layer network whose second layer is fixed (Section 2).
- Batches are drawn uniformly at random from the same $n$ examples at every step. The batch size may grow like any power of $n$ below one, and the learning rate grows in proportion to the batch size.
- Proves that the law of the coordinates of the weights, and the law of the predictions on the training examples, converge to the solution of a pair of self-consistent equations. An example enters through a Poisson process that counts how often it has been drawn (Theorems 2.6 and 2.7).
- Shows that the limit is the same for all batch sizes in that range, once time is counted in epochs (Remark 2.8).
- Proves the same kind of limit for a stochastic differential equation that has the drift and the covariance of SGD. Its limit has a Gaussian noise in place of the Poisson process (Theorem 2.7(b)).
- Shows that for linear regression the two limits have the same overlaps, training error and generalization error. For other models they differ, which the paper shows in simulations with a Huber loss (Section 3.3, Figures 2 and 3).
- Recovers gradient flow on the training loss when the learning rate goes to zero, and the equation of online SGD when the number of examples per dimension goes to infinity (Sections 3.1 and 3.2).
- Computes that SGD with repeated passes has a non-zero overlap with a single-index target of [[Generative exponent|generative exponent]] one at all small enough positive times, counted in epochs, for generic activations, while online SGD keeps overlap zero when the [[Information exponent (definition)|information exponent]] is at least two (Remark 3.1).

## Limits

- The time horizon is a fixed number of epochs. The conclusion names the behaviour at long times, and training to zero loss, as open.
- The number of directions of the predictor is fixed, and only the first-layer weights are trained.
- The gradient must have bounded first and second derivatives as a function of the prediction. The learning rate and the batch size must be at the critical proportion.
- The equations carry memory: the state is a pair of functions of two times, and there is no finite list of numbers that closes.
- The authors state that a language model was used for the derivatives in Remark 3.1 (Acknowledgments).
