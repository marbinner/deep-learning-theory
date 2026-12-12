---
type: paper
title: "A Markov Chain Theory Approach to Characterizing the Minimax Optimality of Stochastic Gradient Descent (for Least Squares)"
authors: [Prateek Jain, Sham M. Kakade, Rahul Kidambi, Praneeth Netrapalli, Venkata Krishna Pillutla, Aaron Sidford]
year: 2017
venue: "37th IARCS Annual Conference on Foundations of Software Technology and Theoretical Computer Science (FSTTCS 2017), LIPIcs volume 93, pp. 2:1--2:10"
arxiv: "1710.09430"
doi: 10.4230/LIPIcs.FSTTCS.2017.2
summary: Proves a finite-time risk bound for the average of the iterates of constant-step stochastic gradient descent on least squares, showing that the averaged iterate attains the statistical minimax rate up to constants.
review: draft
---

## What it shows

- For least squares on examples drawn from a distribution on $\mathbb{R}^d \times \mathbb{R}$ with a finite fourth moment of the input and an invertible second moment matrix, stochastic gradient descent with one example per step and a constant step size below the inverse of the fourth-moment bound has an averaged iterate whose excess risk is bounded by a bias term that decays geometrically in the step at which the average starts — which the paper suggests setting to half the run — and a variance term of order one over the number of averaged iterations (Theorem 1).
- The bound is finite-time and holds when the linear model is misspecified, with the variance term inflated by a factor that measures the misspecification (Theorem 1 and Section 2).
- With the step size set to half the inverse of the fourth-moment bound in the well-specified case, the variance component of the excess risk in the display of Theorem 1 is twice the asymptotic risk constant of the maximum likelihood estimator divided by the number of averaged iterations, which the paper identifies with the minimax optimal rate up to a constant factor (Section 2 and the discussion after Theorem 1).

## Limits

- The analysis is for least squares, a convex quadratic population risk, with one sample per step; the paper does not claim the bound for a non-convex objective or for minibatch gradients.
- The bound is on the excess population risk of the averaged iterate; it does not compare the average with the last iterate at the same number of steps.