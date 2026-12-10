---
type: result
summary: Within the quadratic approximation, preconditioning constant-step-size SGD by the inverse of its gradient-noise covariance makes its stationary distribution the Gaussian posterior exactly.
rigor: heuristic
provenance: published
source: "[[mandt2017stochastic]]"
locator: "Section 4.1, Corollary 4"
assumes: ["[[Gaussian gradient noise with a constant covariance]]", "[[Small constant learning rate]]", "[[Quadratic loss near a minimum]]", "[[Infinite training time]]", "[[The discrete update is approximated by a stochastic differential equation]]", "[[Preconditioned stochastic gradient descent]]"]
independent-of: [data, target, architecture, initialization]
about: ["[[SGD as a Bayesian sampler]]"]
review: draft
---

Under the conditions of [[Constant-step-size SGD has a Gaussian stationary distribution]] and with the [[Preconditioned stochastic gradient descent|preconditioner]]

$$\Phi = \frac{2B}{n} Q^{-1},$$

where $n$ is the number of training examples, $B$ the minibatch size and $Q$ the covariance of the gradient noise of one example, the stationary distribution of constant-step-size SGD is the Gaussian posterior of the quadratic approximation: its covariance is $A^{-1}/n$, the covariance that the posterior of the quadratic loss has, and its mean is the minimum.

```quote
Under assumptions A1-A4, preconditioning with the full inverse noise covariance as in Theorem 2 results in samples from the exact posterior.
```

## Derivation

The source inserts the preconditioner into the Lyapunov equation for the stationary covariance and solves it: with $\Phi = 2(B/n)Q^{-1}$ the equation becomes $A\Lambda + \Phi^{-1}\Lambda A \Phi = (2/n)I$, which $\Lambda = A^{-1}/n$ solves (Section 4.1, proof of Corollary 4). That matrix is the covariance of the Gaussian posterior $\exp(-n\theta^{\top}A\theta/2)$.

## Remarks

- "Exact" is exact within the quadratic approximation and the continuous-time limit: the posterior that is sampled is the Gaussian posterior of the quadratic loss, not the posterior of the network.
- The preconditioner needs the noise covariance and the Hessian at the minimum, neither of which is known in advance; the source estimates the noise covariance online and treats the Hessian as fixed (Section 4.1).
- The source writes the minibatch size as `S` and the training-set size as `N`; they are $B$ and $n$ here.
