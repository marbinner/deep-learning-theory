---
type: result
summary: For logistic regression on data that need not be separable, gradient descent converges in direction to the maximum-margin predictor of a maximal linearly separable subset of the data.
rigor: proved
kind: theorem
provenance: published
source: "[[ji2019implicit]]"
locator: "Section 1.1"
assumes: ["[[Inputs in the unit ball]]", "[[Linear predictor]]", "[[Logistic loss]]", "[[No explicit regularization]]", "[[Zero initialization]]", "[[Step sizes decreasing as the inverse square root of the step]]", "[[Infinite training time]]"]
independent-of: [target]
uses: ["[[Maximum-margin classifier]]"]
shows: ["[[Implicit bias]]"]
review: draft
---

Let every input have norm at most one, and let the loss be the [[logistic loss]]. Run [[gradient descent (definition)|gradient descent]] with step size $\eta_j = 1/\sqrt{j+1}$ from $w_0 = 0$ on the empirical risk of a [[linear predictor]],

$$\mathcal{L}(w) = \frac{1}{n} \sum_{i=1}^n \ell(y_i w^\top x_i).$$

The data determines a maximal linearly separable subset and a [[maximum-margin classifier|maximum-margin predictor]] $\bar u$ of it, orthogonal to the remaining examples, with a positive maximum margin. Then, whether or not the whole data is separable,

$$\lim_{t\to\infty} \frac{w_t}{\lVert w_t \rVert} = \bar u,$$

and the squared distance between the two directions is $O(\log\log t / \log t)$.

> [!notation]
> - $\bar u$ — the maximum-margin predictor of the maximal linearly separable subset of the data, orthogonal to the remaining examples.

```quote
The data uniquely determines a subspace $S$
and a vector $\bar{v}\in S$,
such that if $\eta_{j}\mathrel{\mathop{\ordinarycolon}}=1/\sqrt{j+1}$
and $t^{2}=\Omega(n\ln(t))$,
letting $\Pi_{S}$ denote orthogonal projection onto $S$
and $\bar{w}_{t}\mathrel{\mathop{\ordinarycolon}}=\argmin\mathinner{\left\{\mathcal{R}(w)\mathrel{\mathop{\ordinarycolon}}|w|\leq|w_{t}|\right\}}$
denote the solution to the constrained optimization problem,
then

$\displaystyle|\Pi_{S}w_{t}|=\Theta(1)\qquad$
$\displaystyle\textup{and}\qquad\max\mathinner{\left\{|\Pi_{S}w_{t}-\bar{v}|^{2},\ {}|\Pi_{S}\bar{w}_{t}-\bar{v}|^{2}\right\}}=\mathcal{O}\mathinner{\left(\frac{\ln(t)^{2}}{\sqrt{t}}\right)}.$

If there are examples outside $S$, their projection onto $S^{\perp}$ is linearly separable with maximum margin
predictor $\bar{u}\in S^{\perp}$,
and

$\displaystyle|\Pi_{S^{\perp}}w_{t}|=\Theta(\ln(t))\qquad$
$\displaystyle\textup{and}\qquad\max\mathinner{\left\{\mathinner{\!\left\lvert\frac{w_{t}}{|w_{t}|}-\bar{u}\right\rvert}^{2},\ {}\mathinner{\!\left\lvert\frac{\bar{w}_{t}}{|\bar{w}_{t}|}-\bar{u}\right\rvert}^{2}\right\}}=\mathcal{O}\mathinner{\left(\frac{\ln\ln t}{\ln t}\right)}.$

In particular, $\nicefrac{{w_{t}}}{{|w_{t}|}}\to\bar{u}$ and $\Pi_{S}w_{t}\to\bar{v}$.
```

## Proof

In the source, Theorem 4.1 and Section 4. The proof splits the data into a maximal linearly separable subset and the rest, shows that the risk on the rest is strongly convex over a bounded set, and bounds the angle to the maximum-margin predictor of the separable subset by a Fenchel–Young argument.

## Remarks

- The source writes the iterates as `w_t` and the maximum-margin predictor as `\bar{u}`; this page keeps $\bar u$.
- The statement here is the directional part. The source also proves that the projection of the iterates onto the span of the remaining examples converges to the bounded minimizer of their risk, at rate $O((\log t)^2/\sqrt t)$, so the limit ray does not pass through the origin in general.
- In the separable case the same paper proves the rate for every separable dataset, with step size $\eta_j = 1$; for almost every dataset [[soudry2018implicit]] improves it to $O(1/\log t)$.
