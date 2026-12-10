---
type: paper
title: "Non-asymptotic convergence analysis for the Unadjusted Langevin Algorithm"
authors: [Alain Durmus, Eric Moulines]
year: 2017
venue: "The Annals of Applied Probability 27(3):1551-1587"
arxiv: "1507.05021"
doi: "10.1214/16-AAP1238"
summary: Bounds how fast the unadjusted Langevin algorithm converges to its stationary distribution and how far that distribution is from the target, in total variation distance and with explicit dependence on the dimension.
review: draft
---

## What it shows

- For a potential that is continuously differentiable with a Lipschitz gradient, the overdamped Langevin stochastic differential equation has a unique strong solution from every initial point, and its semigroup is reversible with respect to the target distribution, which is therefore its unique invariant distribution (Section 2, under L 1).
- The Euler–Maruyama discretization of the diffusion is the unadjusted Langevin algorithm, and for a constant step size the algorithm has a unique stationary distribution, which differs from the target in general (Section 1 and Theorem 10).
- Under a twice continuously differentiable potential whose gradient is Lipschitz and which grows at least as a power of the distance from its minimizer outside a ball, the total variation distance between the stationary distribution at a constant step size and the target is at most a constant, independent of the step size, times the square root of the step size (Theorem 10 and the sentence after it).
- With a nonincreasing sequence of step sizes that decreases to zero and whose sum diverges, under L 1 and the geometric ergodicity (3), the law of the algorithm converges to the target in total variation for every initial point that meets one of the two conditions of Proposition 3; the second condition needs the squares of the step sizes to have a finite sum, the constant $A$ to be finite and the logarithm of the constant $C$ divided by the accumulated step size $\Gamma_n$ to be bounded (Proposition 3).

> [!notation]
> - $A$ — the supremum over steps of the expected squared norm of the gradient along the chain, defined in Eq. (11).
> - $C$ — the constant of the geometric ergodicity bound (3) for the law of the algorithm after $n$ steps, started from $x$.
> - $\Gamma_n$ — the accumulated step size after $n$ steps, the sum of the first $n$ step sizes.

## Limits

- The bounds are for the algorithm with exact gradients. The paper does not analyse the version in which the gradient is estimated on a minibatch.
- The constants in the bounds are computable but pessimistic, and in the worst case depend exponentially on the dimension; the paper says so and obtains polynomial dependence only under convexity (Section 2 and Section 3).
- At a fixed step size the stationary distribution is approached as the number of steps goes to infinity; Theorem 10 also bounds the distance after any fixed finite number of steps, by a term that decays geometrically in the number of steps plus a term of order the square root of the step size for a fixed initial point.
