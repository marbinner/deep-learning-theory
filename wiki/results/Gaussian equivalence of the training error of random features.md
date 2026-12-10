---
type: result
summary: The training error of the random features model and that of its Gaussian surrogate converge in probability to the same limit, for a convex loss and a strongly convex penalty.
rigor: proved
kind: theorem
provenance: published
source: "[[hu2022universality]]"
locator: "Theorem 1"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Gaussian feature matrix]]", "[[Labels from a single-index teacher]]", "[[Convex loss and strongly convex penalty]]", "[[Odd activation with bounded derivatives]]", "[[Exact minimizer of the training objective]]", "[[Proportional asymptotics]]"]
shows: ["[[Gaussian equivalence (definition)]]"]
models: ["[[Random features model]]"]
frameworks: ["[[High-dimensional asymptotics]]"]
review: draft
---

Fit the [[Random features model (definition)|random features model]] with $m$ features to $n$ samples by minimizing the objective of [[Convex loss and strongly convex penalty]], and call the minimum value of that objective, divided by $m$, the training error. Do the same with the feature vectors $r_t$ replaced by the surrogate vectors $s_t$ of [[Gaussian surrogate model]], and call the result the surrogate's training error. Then the two converge in probability to the same constant: for every finite constant, the training error of one model converges to it if and only if the training error of the other does.

The source's bound is one-sided. For every tolerance, the probability that either training error differs from the constant by more than twice the tolerance is at most the probability that the other differs from it by more than the tolerance, plus a term that vanishes as $m \to \infty$.

```quote
for $p\geq 1/\varepsilon^{2}$, where $\polylog p$ denotes some function that grows no faster than a polynomial of $\log p$. Consequently,
$$\frac{\Phi_{\boldsymbol{A}}(\tau_{1},\tau_{2})}{p}\overset{\mathcal{P}}{\longrightarrow}c\quad\text{if and only if}\quad\frac{\Phi_{\boldsymbol{B}}(\tau_{1},\tau_{2})}{p}\overset{\mathcal{P}}{\longrightarrow}c,$$
[...]
where $\overset{\mathcal{P}}{\longrightarrow}$ denotes convergence in probability as $p\to\infty$.
```

## Proof

In the source, Section II-D, by Lindeberg's method. The difference between the two objectives is bounded by replacing the feature matrix one row at a time, which needs a leave-one-out analysis of the optimization problem, and the Gaussian comparison is supplied by a central limit theorem for the projections of the feature vector (Theorem 2 of the source).

## Remarks

- The source states the theorem for a perturbed objective whose two extra terms are set to zero for the training error, as its Remark 3 says, and it writes the number of features as `p` and the readout as `\boldsymbol{w}`.
- The source states the theorem under its Assumptions (A.1)–(A.8). Of its Assumption (A.7), which bounds the teacher and the post-processing function of the generalization error, only the bound on the teacher enters the training error: the training error does not involve the post-processing function, and the conditions on it are used by [[Gaussian equivalence of the generalization error of random features]].
- The theorem compares the minimum values of the two objectives, not the fitted coefficients: the two models have different coefficients and different predictions, and only the optimal values agree in the limit.
- The loss is not required to be the squared loss, which is the point of the theorem: for the squared loss the limit is already known from random matrix theory, and the Gaussian equivalence extends the exact limit to the logistic loss, the hinge loss after smoothing, and any other convex loss that meets the condition.
