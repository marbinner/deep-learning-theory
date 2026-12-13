---
type: paper
title: "Exponential Convergence Time of Gradient Descent for One-Dimensional Deep Linear Neural Networks"
authors: [Ohad Shamir]
year: 2019
venue: "Proceedings of the Thirty-Second Conference on Learning Theory (COLT 2019), PMLR 99:2691-2713"
arxiv: "1809.08587"
summary: Proves that gradient descent on a deep linear network whose layers are single scalars needs a number of iterations exponential in the depth, from Xavier-type and from near-identity starts, and that a similar number also suffices.
review: draft
---

## What it shows

- Take an objective that is a function of the product of $L$ scalar weights, Lipschitz, increasing near zero and lowest only at a product below $-1/2$ (its Assumption 1). Gradient descent from independent zero-mean, unit-variance weights (its Assumption 2, which Gaussian and uniform weights meet) needs at least $\exp(\Omega(L))$ iterations to come within a constant of the optimum. This holds with probability at least $1 - \exp(-\Omega(L))$ and for any step size up to an exponential in the depth (its Theorem 1). The reason it gives is that the product of a constant share of the weights is exponentially small in $L$, and so is the gradient, everywhere within a bounded distance of the start.
- The same lower bound holds for any step size below a constant when every weight starts within a small power of $1/L$ of one and the product starts between two positive constants (its Assumption 3 and Theorem 2). Gradient descent first shrinks the weights. Their product then falls to $\exp(-\Omega(L))$ and stays in a flat region for exponentially many steps until one weight changes sign.
- For the squared loss with a negative target and a start that meets its Assumption 4, $\exp(\tilde{O}(L)) \cdot \max\{1, \log(1/\varepsilon)\}$ iterations suffice to come within $\varepsilon$ of the optimum (its Theorem 3), so the lower bounds are nearly tight.
- In experiments with $25 \times 25$ matrices, the squared loss to the target $-I$ and depths $2$ to $8$, the number of iterations grows exponentially with the depth from Xavier starts and from near-identity starts with a small variance, but not from near-identity starts with a variance of one over the width times the depth (Section 4).

> [!notation]
> - $\varepsilon$ — how far from the optimum the objective is required to come.

The source writes the depth as `k`.

## Limits

The theorems are for networks whose every layer is one unit wide, where the product must pass through zero to change sign. The paper says that in more dimensions the product can go around such a point. Its other experiments suggest that exponential time, though possible, is not common there, and it does not claim that gradient descent fails on deep linear networks in general (Sections 1 and 4).
