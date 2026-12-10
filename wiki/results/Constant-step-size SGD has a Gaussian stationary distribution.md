---
type: result
summary: Under Gaussian gradient noise, a small constant learning rate and a loss that is quadratic near the minimum, constant-step-size SGD has a Gaussian stationary distribution whose covariance is proportional to the learning rate.
rigor: heuristic
provenance: published
source: "[[mandt2017stochastic]]"
locator: "Section 3.2, Equations (11)-(13)"
assumes: ["[[Gaussian gradient noise with a constant covariance]]", "[[Small constant learning rate]]", "[[Quadratic loss near a minimum]]", "[[Infinite training time]]", "[[The discrete update is approximated by a stochastic differential equation]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization]
about: ["[[SGD as a Bayesian sampler]]"]
review: draft
---

Under [[Gaussian gradient noise with a constant covariance]], a [[Small constant learning rate|small constant learning rate]], [[Quadratic loss near a minimum|a loss that is quadratic near its minimum]], [[Infinite training time]] and the [[The discrete update is approximated by a stochastic differential equation|approximation of the discrete update by a stochastic differential equation]], [[Stochastic gradient descent (definition)|constant-step-size SGD]] is an Ornstein–Uhlenbeck process whose stationary distribution is Gaussian with covariance $\Lambda$ that solves

$$\Lambda A + A \Lambda = \frac{\eta}{B} Q,$$

where $A$ is the Hessian of the loss at the minimum, $Q$ the covariance of the gradient noise of one example, $\eta$ the learning rate and $B$ the minibatch size. The stationary covariance is therefore proportional to the learning rate and inversely proportional to the Hessian and the minibatch size, and the stationary distribution is centred on the minimum.

```quote
This connection helps us analyze properties of SGD because the Ornstein-Uhlenbeck process has an analytic stationary distribution $q(\theta)$ that is Gaussian.
```

> [!notation]
> - $\Lambda$ — the covariance of the stationary distribution of the parameters.

## Derivation

The source replaces the discrete update by a stochastic differential equation (its Equation 11) under the four assumptions, and solves for the stationary distribution of the resulting multivariate Ornstein–Uhlenbeck process. The stationary distribution is Gaussian, and its covariance solves the Lyapunov equation above, which is the source's Equation (13); the source reads the scaling in the learning rate, the Hessian and the batch size from that equation without solving it (Section 3.2 and Appendix B).

## Remarks

- The result is a derivation from an approximation and not a theorem about a finite-step method: the discrete iteration is replaced by a stochastic differential equation, and the loss is quadratic only near the minimum.
- The source writes the stationary covariance as `Σ`, the Hessian as `A`, the learning rate as `ε` and the minibatch size as `S`; they are $\Lambda$, $A$, $\eta$ and $B$ here.
- The result holds for any model whose loss is quadratic near a minimum, so it names no model system, architecture or initialization; the data and the target enter only through the Hessian and the noise covariance.
