---
type: paper
title: "Gradient Descent Only Converges to Minimizers: Non-Isolated Critical Points and Invariant Regions"
authors: [Ioannis Panageas, Georgios Piliouras]
year: 2016
arxiv: "1605.00405"
doi: "10.4230/LIPIcs.ITCS.2017.2"
venue: "8th Innovations in Theoretical Computer Science Conference (ITCS 2017), LIPIcs volume 67, article 2"
summary: Proves that for a twice continuously differentiable function with bounded Hessian, the initializations from which gradient descent converges to a strict saddle have measure zero, with no assumption that the critical points are isolated.
review: draft
---

## What it shows

- Defines the critical points of a twice continuously differentiable function and the strict saddle among them (Section 2, Definition 1), and restates the result it extends in Section 1, that with globally Lipschitz gradient and isolated critical points the set of initial conditions that gradient descent converges to a strict saddle point has measure zero.
- Proves Theorem 2: with the Hessian bounded by $L$ and a constant step size below $1/L$, the set of initial conditions from which gradient descent converges to a strict saddle has Lebesgue measure zero, with no assumption that the critical points are isolated.
- Proves Theorem 3, the same statement on an open convex set that is forward invariant under the gradient descent map, where the gradient need not be globally Lipschitz, and Theorem 4, that a step size below two over the smallest Hessian norm at the local minima is a necessary condition for convergence to local minima from almost every initialization.
- Gives three examples: a quadratic with a line of strict saddles to which effectively no trajectories converge, as the value of practically all trajectories goes to $-\infty$, a quartic that is not globally Lipschitz handled by Theorem 3, and the step size above the bound of Theorem 4, at which the iteration cycles.

## Limits

The theorems are measure-zero statements about deterministic gradient descent: they exclude a set of initial conditions that depends on the function, they say nothing about how many steps the escape takes, and the corollary that the limit is a local minimum assumes the iterates converge; [[du2017gradient]] shows that the escape can take exponential time.
