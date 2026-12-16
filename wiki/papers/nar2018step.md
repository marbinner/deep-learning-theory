---
type: paper
title: "Step Size Matters in Deep Learning"
authors: [Kamil Nar, S. Shankar Sastry]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1805.08890"
summary: Gives necessary step-size bounds for deep linear networks and shows identity initialization, equivalent to zero initialization of linear residual networks, allows the largest step size for symmetric positive semidefinite targets.
review: draft
---

## What it shows

- Views gradient descent on a neural network as a discrete-time nonlinear dynamical system and links convergence to the Lyapunov stability of the equilibria (Section 1 and Section 2).
- For a deep linear network minimizing squared error with whitened inputs, proves necessary upper bounds on the step size for convergence to a given solution and, for a global optimum, a bound that decreases with depth and the largest singular value of the target matrix (Theorem 1 and Corollary 1).
- For symmetric positive semidefinite targets, shows that identity initialization allows convergence to the symmetric positive semidefinite root with a linear rate at every step size satisfying the bound of Theorem 2, and notes that this provides a case in which the bound (4) of Corollary 1 is almost tight (Remark 3); it notes that identity initialization of a deep linear network is equivalent to zero initialization of a linear residual network (Theorem 2, Remark 3 and Remark 4).
- For a two-layer ReLU network with fixed bias minimizing squared error, proves that convergence to a solution implies an upper bound on the product of input norm and output norm that is inversely proportional to the step size (Theorem 4).

## Limits

- The exact step-size theorems are for deep linear networks with squared error and whitened inputs; the nonlinear result is a two-layer ReLU network with fixed hidden bias and squared error, not a finite nonlinear residual network.
- The bounds of Theorem 1 and Corollary 1 are necessary conditions for convergence to a solution, while the bound of Theorem 2 is sufficient under identity initialization; none is stated relative to the Hessian at initialization or to the threshold two over the largest initial Hessian eigenvalue.
- The equivalence between identity-initialized deep linear networks and zero-initialized linear residual networks is used as an explanation of residual-network training; it does not establish a maximum recoverable step size for nonlinear residual networks.
- The experiments are small illustrative runs with two-layer ReLU networks on a one-dimensional target, not residual-network experiments.
