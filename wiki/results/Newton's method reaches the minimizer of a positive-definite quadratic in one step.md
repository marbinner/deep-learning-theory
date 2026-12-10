---
type: result
summary: On a strongly convex quadratic objective, a Newton step with unit step size reaches the unique minimizer from any starting point in one iteration.
rigor: proved
kind: theorem
provenance: published
source: "[[bottou2018optimization]]"
locator: "Section 6, Equation (6.2) and the paragraph after it"
assumes: ["[[Newton's method]]", "[[A strongly convex quadratic objective]]"]
independent-of: [data, target, architecture, initialization, regime]
review: draft
---

Let the training objective be [[A strongly convex quadratic objective|a strongly convex quadratic]] in the parameters, with Hessian $H$ positive definite, and run [[Newton's method]] with step size $\eta = 1$ from any initial parameters $\theta_0$. Then the first iterate is the unique minimizer:

$$\theta_1 = \theta_0 - H^{-1} \nabla_\theta \mathcal{L}(\theta_0) = \theta^\star .$$

The result is about the exact Newton step on a quadratic; it does not need data, a model or a network, and it holds in every dimension.

```quote
For instance, when $F$ is a strongly convex quadratic with unique minimizer $w_{*}$, the full gradient method (6.1) generally requires many iterations to approach the minimizer, but from any initial point $w_{1}$ the iteration (6.2) with $B=(\nabla^{2}F(w_{1}))^{-1/2}$ and $\alpha_{1}=1$ will yield $w_{2}=w_{*}$. These latter choices correspond to a single iteration of Newton’s method [52].
```

## Proof

By completing the square (this note's own proof): a quadratic with positive-definite Hessian is minimized where its gradient vanishes, and one Newton step solves that linear equation. The source states the result without proof, as an illustration after (6.2); its iteration (6.2) applies a change of variables with the inverse square root of the Hessian and step size one, which is the Newton step in the original variables.

## Remarks

- The source states it as an illustration of why second-order information is useful, not as a theorem with a number.
- The one-step property fails for a non-quadratic objective: the step then solves the linear model at the current point, and the iterate is the minimizer of that model, not of the objective.
- The Hessian must be positive definite for the step to be defined and to point downhill; the source assumes a strongly convex quadratic, which gives this.