---
type: result
summary: In linear regression, at a fixed ideal difficulty score whose two labels are equally likely, an SGD step on an easier example has an expected convergence rate at least as large.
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

Let the data follow a [[Linear regression (definition)|linear regression]] model and fit it by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the [[Squared loss|squared loss]] with a constant learning rate. Fix the [[Ideal difficulty score|ideal difficulty score]] $\Psi$ of the sampled example, and assume that at that score the two labels the score attains are equally likely, which is the source's symmetry assumption (Eq. (7)) and implies that the joint distribution of inputs and labels is symmetric about the optimal hypothesis ([[Symmetric data distribution at fixed difficulty]]). Then, at step $t$, the [[Expected convergence rate of SGD|expected convergence rate]] is monotonically decreasing in $\Psi$: if $\Psi_1 < \Psi_2$, the expected convergence rate at $\Psi_1$ is at least the rate at $\Psi_2$. If the learning rate is below the bound that the source gives, the rate is also monotonically increasing in the distance between the current parameters and the optimal ones.

```quote
At time $t$ the expected convergence rate for training point ${\mathbf{x}}$ is monotonically decreasing with the Difficulty Score $\Psi({\mathbf{X}})$. If the step size coefficient is sufficiently small so that $\eta\leq\frac{\mathbb{E}[r^{2}\cos^{2}\vartheta]}{\mathbb{E}[r^{4}\cos^{2}\vartheta]}$, it is likewise monotonically increasing with the distance $\lambda$ between the current estimate of the hypothesis ${\mathbf{w}}_{t}$ and the optimal hypothesis $\bar{\mathbf{w}}$.
```

## Proof

In the source, Section 3.1: the expected convergence rate is written as a function of the difficulty score, and its derivative with respect to the score is a negative constant times a non-negative expectation times the score, so it is non-positive.

## Remarks

- The source proves the first monotonicity for the gradient step of its Eq. (2), and says that a version of the theorem without a bound on the step size would be stronger and is not stated (Section 3.1); the bound it gives on `η`, the step size coefficient, is needed for the second, in the distance to the optimum, and the statement names [[Small constant learning rate]] for that part. The parallel statement for the hinge loss does assume a small step size (Theorem 4.3).
- The theorem is about one step and a fixed current hypothesis. It does not by itself say that a full curriculum reaches a better minimum, or that it improves the final test error; the source proves it for the convex problem and reports separate experiments with deep networks ([[weinshall2018curriculum]]).
- The source proves the analogous statement for binary classification with the hinge loss in Theorem 4.3.
