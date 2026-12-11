---
type: paper
title: "High-Dimensional Continuous Control Using Generalized Advantage Estimation"
authors: [John Schulman, Philipp Moritz, Sergey Levine, Michael I. Jordan, Pieter Abbeel]
year: 2016
venue: "International Conference on Learning Representations (ICLR) 2016"
arxiv: "1506.02438"
summary: "Introduces generalized advantage estimation, an exponentially weighted average of k-step advantage estimators that trades the bias of an approximate value function against the variance of the policy gradient."
review: draft
---

## What it shows

- Defines the generalized advantage estimator, the exponentially weighted average of the `k`-step sums of the temporal-difference residuals of an approximate value function; the `k`-step sums telescope, and the average simplifies by a geometric series to a discounted sum of those residuals with the product of the discount factor and a second parameter as its rate (Section 3, Equations 11 to 16).
- Shows that setting the second parameter to zero gives the one-step residual, which is `γ`-just only when the value function is the true discounted value function but typically has much lower variance, and that setting it to one gives the empirical return minus the value function, which leaves the discounted policy gradient unbiased whatever the accuracy of the value function but has high variance; intermediate values interpolate between the two (Section 3, Equations 17 and 18).
- Defines a `γ`-just advantage estimator as one that leaves the discounted policy gradient unbiased, and gives a sufficient condition for an estimator to be `γ`-just (Definition 1, Proposition 1, proved in Appendix B).
- Interprets the estimator as the discounted return of a reward-shaping transformation of the MDP whose shaping function is the value function and whose discount is the product of the two parameters (Section 4, Equations 20 to 25).
- Reports experiments on cart-pole and on simulated 3D biped and quadruped locomotion, with the policy optimized by trust region policy optimization and the value function fitted within a trust region, in which intermediate values of the second parameter, roughly `0.92` to `0.99`, perform best (Sections 6.1 to 6.3).

## Limits

The analysis is called informal by the authors: they provide intuition and a bias-variance account and give no convergence guarantee for the policy optimization (Section 7). The empirical evidence is on simulated control tasks, and the paper says that its main experimental validation of generalized advantage estimation is in that domain (Section 7). The formula itself had been proposed before, in online actor-critic methods, and the paper's stated contribution is the analysis and the wider range of algorithms it applies to (Section 1).
