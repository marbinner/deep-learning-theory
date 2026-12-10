---
type: paper
title: "Exact Mean Square Linear Stability Analysis for SGD"
authors: [Rotem Mulayoff, Tomer Michaeli]
year: 2024
venue: "Conference on Learning Theory (COLT) 2024"
arxiv: "2306.07850"
summary: Derives the exact step size for mean square linear stability of stochastic gradient descent at an interpolating minimum, shows that the threshold grows with the batch size, and gives the covariance around a regular minimum.
review: draft
---

## What it shows

- The mean of the linearized dynamics of SGD around a twice differentiable minimum is the mean of gradient descent's, so it is bounded if and only if the step size is at most two over the largest Hessian eigenvalue (Theorem 2).
- At a twice differentiable interpolating minimum — one at which every per-sample gradient vanishes and every per-sample Hessian is positive semidefinite — the squared deviation of the iterates from the minimum, in the orthogonal complement of the null space of the Hessian, is bounded if and only if the step size is at most an explicit threshold, and it tends to zero below it (Theorem 5). The threshold is two over the largest eigenvalue of the product of two matrices built from the per-sample Hessians, the Hessian, the batch size and the number of examples.
- The threshold is a non-decreasing function of the batch size, so reducing the batch can only decrease stability (Proposition 6).
- The threshold equals that of a mixture process that takes a full-batch gradient step with probability one minus a quantity and a single-example gradient step with the complementary probability, which is about one over the batch size (Proposition 7). A bound on the batch size at which the SGD threshold is within a factor of the gradient-descent threshold follows (Proposition 8).
- Two necessary conditions for stability are explicit and need only the Hessian, the per-sample Hessians and the batch size; the first involves the variance of the per-sample curvature along the top eigenvector of the Hessian (Proposition 9).
- A broader class of minima — twice differentiable minima whose per-sample Hessians are positive semidefinite but whose per-sample gradients need not vanish — has the same stability threshold in the orthogonal complement of the null space (Theorem 11), and the limit of the covariance of the iterates is given in closed form (Theorem 12), with the limiting expected squared distance to the minimum, expected loss and expected squared gradient norm (Corollary 13).
- Trains single-hidden-layer ReLU networks with a quadratic loss on a subset of MNIST: the sharpness of the minima reached follows the predicted threshold, and for batch sizes from 32 upward it nearly coincides with the gradient-descent threshold two over the step size (Section 4, Figure 1).

## Limits

- The stability analysed is mean-square stability of the linearized dynamics. The paper says that the nonlinear dynamics may leave a linearly unstable minimum for another point where the generalized sharpness is lower, and leaves open whether SGD has a stabilizing mechanism like the one shown for gradient descent (Section 3.1).
- The threshold is exact for interpolating minima and, in the orthogonal complement of the null space, for regular minima; the paper gives no threshold for the whole trajectory of a non-interpolating minimum, where the iterates wander in the null space (Section 3.2).
- The paper contrasts mean-square stability with stability in probability, which is weaker and can hold above the mean-square threshold (Section 3.1, Section 5).
- The closed-form threshold requires the largest eigenvalue of a matrix of the size of the squared parameter dimension, so the paper computes bounds on it rather than the threshold itself in the experiments (Section 4).
- The experiments use one architecture, one dataset (MNIST) and a quadratic loss, at a single initialization and with a learning-rate warm-up; the paper says that SGD converged at its mean-square stability threshold in that setting (Section 4).