---
type: paper
title: "Loss landscapes and optimization in over-parameterized non-linear systems and neural networks"
authors: [Chaoyue Liu, Libin Zhu, Mikhail Belkin]
year: 2022
venue: "Applied and Computational Harmonic Analysis"
doi: 10.1016/j.acha.2021.12.009
arxiv: "2003.00307"
summary: Argues that over-parameterized non-linear systems, including wide neural networks, satisfy a local form of the Polyak-Łojasiewicz condition, which gives a global minimum and linear convergence of gradient descent.
review: draft
---

## What it shows

- Defines the PL$^\ast$ condition for a non-negative loss on a set of parameters: the squared norm of the gradient is at least a positive constant times the loss itself, at every parameter in the set. This is the local form of the Polyak–Łojasiewicz inequality for a loss whose minimum is zero, with a constant twice the one of the form that carries the factor one half.
- Observes that the loss landscape of an over-parameterized system is typically not convex in any neighbourhood of a global minimizer, and Proposition 2 gives conditions under which it is not.
- Theorem 1: if the map from parameters to outputs is uniformly conditioned on a set, meaning the smallest eigenvalue of its tangent kernel is bounded below there, then the square loss satisfies the PL$^\ast$ condition there with the same constant.
- Theorem 4: a sufficiently wide fully connected network with twice differentiable activations, a random Gaussian initialization and a positive-definite tangent kernel at initialization satisfies the PL$^\ast$ condition with a positive constant in a ball of any fixed radius around the initialization.
- Theorem 6: if the square loss satisfies the PL$^\ast$ condition in a ball whose radius is twice the Lipschitz constant of the map times the norm of the initial residual, divided by the constant, then a global minimizer exists in that ball and gradient descent with a small enough step size converges to one at a linear rate. Theorem 7 gives the stochastic version.
- Theorem 8 combines the two: gradient descent on a sufficiently wide network converges linearly to a global minimizer.

## Limits

- The PL$^\ast$ condition is local: it holds in a ball around the initialization, not on the whole parameter space, and the width needed grows with the radius and with the condition number of the tangent kernel at initialization.
- The activations are assumed twice differentiable, which excludes ReLU in the statement of Theorem 4; the authors say they believe the result extends to ReLU in the hidden layers.
- The paper proves that only over-parameterized systems can satisfy the condition for every label vector: an under-parameterized system has a degenerate tangent kernel, so the condition fails there.
- The main results (Theorems 1, 4, 6 and 8) are for the square loss on a system of equations; Theorem 14 extends the convergence result to a general smooth loss. The paper does not treat cross-entropy.
- The rate of Theorem 6 is stated with the factor `1 - ημ` in the paper's notation, and its proof, Eqs. (57)-(58), gives the same factor; the step from the smoothness bound to it uses twice the constant of Definition 3, and the note on the theorem records the factor the definition gives.
