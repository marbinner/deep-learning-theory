---
type: definition
kind: quantity
summary: How far the value of the training objective at an iterate lies above the smallest value the objective takes.
aliases: [Suboptimality, Objective gap]
review: draft
---

The **suboptimality** of a parameter vector $\theta$ for a training objective $\mathcal{L}$ whose smallest value is $\mathcal{L}^\star$ is

$$\mathcal{L}(\theta) - \mathcal{L}^\star .$$

It is non-negative, and it is zero exactly at a global minimizer. A convergence rate is usually a bound on the suboptimality of an averaged iterate, in expectation over the draws of the stochastic gradients.

## Remarks

- For a convex objective the suboptimality is an upper bound on how far the parameters are from a minimizer, up to the strong convexity constant; for a non-convex objective it can be small at a point that is far from any minimizer.
- A bound on the suboptimality is not a bound on the test error: it measures the value of the objective that training minimizes, on the sample or in expectation, and says nothing about examples that training did not see.
