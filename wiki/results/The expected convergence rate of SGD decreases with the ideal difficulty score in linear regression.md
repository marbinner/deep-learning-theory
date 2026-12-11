---
type: result
summary: In linear regression with a symmetric data distribution, an SGD step on an example of smaller ideal difficulty has an expected convergence rate at least as large, so sampling easier examples first accelerates the approach to the optimum.
rigor: proved
kind: theorem
provenance: published
source: "[[weinshall2020theory]]"
locator: "Theorem 3.3"
assumes: ["[[Symmetric data distribution at fixed difficulty]]", "[[Linear regression (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Small constant learning rate]]"]
independent-of: [regime, initialization]
quantity: ["[[Expected convergence rate of SGD]]"]
about: ["[[Curriculum learning]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let the data follow a [[Symmetric data distribution at fixed difficulty|symmetric data distribution at a fixed ideal difficulty score]], and fit [[Linear regression (definition)|linear regression]] by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the [[Squared loss|squared loss]] with a constant learning rate. At step $t$, condition on an example whose [[Ideal difficulty score|ideal difficulty score]] is $\Psi$. Then the [[Expected convergence rate of SGD|expected convergence rate]] is monotonically decreasing in $\Psi$: if $\Psi_1 < \Psi_2$, the expected convergence rate at $\Psi_1$ is at least the rate at $\Psi_2$. If the learning rate is below the bound that the source gives, the rate is also monotonically increasing in the distance between the current parameters and the optimal ones.

```quote
At time $t$ the expected convergence rate for training point ${\mathbf{x}}$ is monotonically decreasing with the Difficulty Score $\Psi({\mathbf{X}})$. If the step size coefficient is sufficiently small so that $\eta\leq\frac{\mathbb{E}[r^{2}\cos^{2}\vartheta]}{\mathbb{E}[r^{4}\cos^{2}\vartheta]}$, it is likewise monotonically increasing with the distance $\lambda$ between the current estimate of the hypothesis ${\mathbf{w}}_{t}$ and the optimal hypothesis $\bar{\mathbf{w}}$.
```

## Proof

In the source, Section 3.1: the expected convergence rate is written as a function of the difficulty score, and its derivative with respect to the score is a negative constant times a non-negative expectation times the score, so it is non-positive.

## Remarks

- The first monotonicity, in the ideal score, is proved for every step size. The bound on the learning rate is needed for the second, in the distance to the optimum, and the statement names [[Small constant learning rate]] for that part.
- The theorem is about one step and a fixed current hypothesis. It does not by itself say that a full curriculum reaches a better minimum, or that it improves the final test error; the source proves it for the convex problem and reports separate experiments with deep networks ([[weinshall2018curriculum]]).
- The source proves the analogous statement for binary classification with the hinge loss in Theorem 4.3.
