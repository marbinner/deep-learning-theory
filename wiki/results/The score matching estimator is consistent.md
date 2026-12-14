---
type: result
summary: The exact minimizer of the sample score matching objective converges in probability to the true parameter, which the paper asserts in a corollary whose own proof it omits.
rigor: heuristic
provenance: published
source: "[[song2020sliced]]"
locator: "Appendix B.4, Corollary 1"
assumes: ["[[Score matching estimator]]", "[[Smooth data density with a finite score moment]]", "[[Differentiable model score with a decaying boundary term]]", "[[Well-specified identifiable model with a positive density]]", "[[Compact parameter space with Lipschitz model scores]]", "[[Exact minimizer of the training objective]]", "[[Sample size tending to infinity]]", "[[Score matching objective]]"]
independent-of: [target, initialization]
about: ["[[Score matching]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Suppose the data density and the model score satisfy [[Smooth data density with a finite score moment]] and [[Differentiable model score with a decaying boundary term]], the model satisfies [[Well-specified identifiable model with a positive density]] and [[Compact parameter space with Lipschitz model scores]], and the fitted parameters are an [[Exact minimizer of the training objective|exact minimizer]] of the sample objective of the [[Score matching estimator]]. Then, as the [[Sample size tending to infinity|sample size tends to infinity]], the estimator converges in probability to the true parameter $\theta^\star$.

```quote
Under similar assumptions used in Theorem 2 and Theorem 3, we can also conclude that the score matching estimator $\hat{{\boldsymbol{\theta}}}_{N}\triangleq\argmin_{{\boldsymbol{\theta}}\in\Theta}\hat{J}({\boldsymbol{\theta}};\mathbf{x})$ is consistent

$$\displaystyle\hat{{\boldsymbol{\theta}}}_{N}\overset{p}{\to}{\boldsymbol{\theta}}^{*}$$

[...]
```

## Derivation

The source states the corollary under assumptions similar to those of Theorems 2 and 3 and gives no proof of its consistency: its proof computes the variance of the gradient and then says that "the other part of the proof is similar to that of Theorem 2 and Theorem 3 and is thus obmitted" (Appendix B.4). What the paper does give is the proof of the analogous statement for its own sliced estimator, in Appendix B.3: the objective is zero only at the true parameter, the sample objective converges to the population one uniformly over the parameter space, and so the exact minimizer of the sample objective converges in probability to the true parameter. The paper says that the standard estimator's proof is similar to that one; it does not write it, and this note does not know which of the two theorems' assumptions the corollary's "similar" means for consistency.

## Remarks

- The source writes `θ̂_N` for the estimator, `N` for the sample size and `Ĵ` for the sample objective; this note writes $\hat\theta$, $n$ and $\tilde J$.
- The corollary states its assumptions as "similar" to those of Theorems 2 and 3 rather than listing them. The assumptions of Theorem 2 are the whole of Assumptions 1 to 8 (Appendix B.3, Theorem 2, states it that way): the differentiability and finite moments of the two scores, the boundary condition, the conditions on the projection vectors, identifiability and positiveness, the compact parameter space and the Lipschitz conditions of [[Compact parameter space with Lipschitz model scores]]. This note names those of them that say something of the standard estimator and leaves out the two that restrict the projection vectors, [[Projection vectors with a positive definite second moment]] and Assumption 8 on its fourth moment: the standard estimator has no projection vectors.
- Theorem 3 adds [[Lipschitz second parameter derivatives of the model log-density]] (Assumption 9), and this note does not name it. The corollary states both of its claims under the same "similar assumptions used in Theorem 2 and Theorem 3", and the paper does not say which of them each half needs; this note records the consistency half alone, without Assumption 9, because Appendix B.4 states the assumption under the words "For the proof of asymptotic normality we need the following extra assumptions" and Section 4.2 asks for it as "an extra assumption to prove asymptotic normality". This is a reading of where the paper puts the assumption and not a claim that the consistency argument does not use it.
- The source also states that the estimator is asymptotically normal. It says that there is no published proof of asymptotic normality for the standard estimator and that the argument is similar to the one for the sliced case (Section 4.2, Remark 3). This note records only consistency, and states it with `rigor: heuristic` because the paper gives no proof for the standard estimator: its proof of the corollary computes the variance of the gradient and omits the rest.
- The source calls the earlier result of Hyvärinen (2005) a "local consistency", because Hyvärinen showed only that the objective is zero if and only if the parameter is the true one; the paper says that this is "a weaker notion of consistency compared to our settings" (Section 4.1, Remark 1).
- The result is about the minimizer of the sample objective. It does not say that gradient descent on a network reaches that minimizer, and it makes no statement about the score at inputs far from the data.
