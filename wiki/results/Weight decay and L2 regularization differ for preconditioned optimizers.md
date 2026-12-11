---
type: result
summary: For an optimizer that rescales the gradient coordinate by coordinate, no coefficient of a quadratic penalty gives the same iterates as decaying the weights at every step.
rigor: proved
kind: proposition
provenance: published
source: "[[loshchilov2019decoupled]]"
locator: "Proposition 2, with the proof in Appendix A"
assumes: ["[[Weight decay (definition)]]", "[[L2 regularization (definition)]]", "[[Preconditioned stochastic gradient descent]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Weight decay]]"]
review: draft
---

Let [[Preconditioned stochastic gradient descent]] run on the batch losses $f_t$ with a preconditioning matrix $\Phi_t$ that is not a multiple of the identity, so that its step on the loss alone is

$$\theta_t = \theta_{t-1} - \Phi_t\,\nabla f_t(\theta_{t-1}) .$$

Then there is no coefficient of the [[L2 regularization (definition)|L2 penalty]] such that running the same optimizer on $f_t(\theta) + \frac{\lambda'}{2}\lVert\theta\rVert^2$ without decay gives the iterates of the [[Weight decay (definition)|weight decay]] of strength $\lambda$,

$$\theta_t = (1 - \eta\lambda)\,\theta_{t-1} - \Phi_t\,\nabla f_t(\theta_{t-1}) ,$$

for any $\lambda > 0$.

The penalized step is $\theta_{t-1} - \Phi_t\bigl(\nabla f_t(\theta_{t-1}) + \lambda'\theta_{t-1}\bigr) = (I - \lambda'\Phi_t)\theta_{t-1} - \Phi_t\nabla f_t(\theta_{t-1})$. Its first term equals $(1-\eta\lambda)\theta_{t-1}$ for every $\theta_{t-1}$ only if $\lambda'\Phi_t = \eta\lambda I$, that is if $\Phi_t$ is a multiple of the identity.

```quote
Let $O$ denote an optimizer that has iterates $\bm{\theta}_{t+1}\leftarrow\bm{\theta}_{t}-\alpha\mathbf{M}_{t}\nabla f_{t}(\bm{\theta}_{t})$ when run on batch loss function $f_{t}(\bm{\theta})$ without weight decay, and
$\bm{\theta}_{t+1}\leftarrow(1-\lambda)\bm{\theta}_{t}-\alpha\mathbf{M}_{t}\nabla f_{t}(\bm{\theta}_{t})$ when run on $f_{t}(\bm{\theta})$ with weight decay, respectively, with $\mathbf{M}_{t}\neq k\mathbf{I}$ (where $k\in\mathbb{R}$).
Then, for $O$ there exists no L2 coefficient $\lambda^{\prime}$ such that running $O$ on batch loss $f^{\text{reg}}_{t}(\bm{\theta})=f_{t}(\bm{\theta})+\frac{\lambda^{\prime}}{2}\left\lVert\bm{\theta}\right\rVert_{2}^{2}$ without weight decay is equivalent to running $O$ on $f_{t}(\bm{\theta})$ with decay $\lambda\in\mathbb{R}^{+}$.
```

## Proof

In the source, Appendix A: comparing the two iterations, written there as Equations (7) and (8), and setting them equal for all parameter vectors. Equality would need the preconditioner to be a multiple of the identity. The source's `λ` is the decay factor per step and its `λ′` the coefficient of the penalty; in Proposition 1 the two iterates coincide when the penalty coefficient is the decay factor divided by the learning rate, but Proposition 2 assumes the preconditioner is not a multiple of the identity, and its proof shows that no coefficient gives the decay's iterates. This note writes the decay strength as $\lambda$ and its per-step factor as $\eta\lambda$.

## Remarks

- The source proves the result for an optimizer whose preconditioner at each step is not a multiple of the identity, and shows in its Proposition 3 that in the special case of a fixed diagonal preconditioner the decay is the same as a scale-adjusted penalty, in which the penalty on a coordinate grows with the square root of the inverse of its step size. Its Section 2 notes that Proposition 3 does not apply directly to practical adaptive methods, whose preconditioner changes at every step.
- What the two rules do instead: with a penalty, the gradient of the penalty is rescaled by $\Phi_t$ along with the loss gradient, so a coordinate with a large typical gradient magnitude is penalized less. With the decay, every coordinate is multiplied by the same factor.
- The result is about the iterates. That a difference in iterates makes a difference in test accuracy is a separate, empirical statement.
