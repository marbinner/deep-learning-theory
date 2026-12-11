---
type: result
summary: If the model is well specified, identifiable and positive, the parameter space is compact with Lipschitz scores, and the objective is minimized exactly, the source asserts that the estimator converges to the true parameter.
rigor: heuristic
provenance: published
source: "[[song2020sliced]]"
locator: "Appendix B.4, Corollary 1"
assumes: ["[[Score matching estimator]]", "[[Smooth data density with a finite score moment]]", "[[Differentiable model score with a decaying boundary term]]", "[[Well-specified identifiable model with a positive density]]", "[[Compact parameter space with Lipschitz model scores]]", "[[Exact minimizer of the training objective]]", "[[Sample size tending to infinity]]", "[[Score matching objective]]"]
independent-of: [target, initialization]
about: ["[[Score matching]]"]
review: draft
---

Suppose the data density and the model score satisfy [[Smooth data density with a finite score moment]] and [[Differentiable model score with a decaying boundary term]], the model satisfies [[Well-specified identifiable model with a positive density]] and [[Compact parameter space with Lipschitz model scores]], and the fitted parameters are an [[Exact minimizer of the training objective|exact minimizer]] of the sample objective of the [[Score matching estimator]]. Then, as the [[Sample size tending to infinity|sample size tends to infinity]], the estimator converges in probability to the true parameter $\theta^\star$.

```quote
Under similar assumptions used in Theorem 2 and Theorem 3, we can also conclude that the score matching estimator $\hat{{\boldsymbol{\theta}}}_{N}\triangleq\argmin_{{\boldsymbol{\theta}}\in\Theta}\hat{J}({\boldsymbol{\theta}};\mathbf{x})$ is consistent

$$\displaystyle\hat{{\boldsymbol{\theta}}}_{N}\overset{p}{\to}{\boldsymbol{\theta}}^{*}$$

[...]
```

## Derivation

The source states the corollary under assumptions similar to those of Theorems 2 and 3, whose consistency proof for the sliced estimator is in Appendix B.3. Its proof of the corollary computes the variance of the gradient and then says that "the other part of the proof is similar to that of Theorem 2 and Theorem 3 and is thus obmitted" (Appendix B.4). The argument is therefore the one sketched for the sliced estimator: Lemma 1 and Theorem 1 give that the objective is zero only at the true parameter, so the population objective has a unique minimizer; the Lipschitz condition and the compact parameter space give uniform convergence of the sample objective to it; the exact minimizer of the sample objective then converges in probability to the unique minimizer of the population objective. A complete proof for the standard estimator is not given in the paper.

## Remarks

- The source writes `θ̂_N` for the estimator, `N` for the sample size and `Ĵ` for the sample objective; this note writes $\hat\theta$, $n$ and $\tilde J$.
- The source also states that the estimator is asymptotically normal, under [[Lipschitz second parameter derivatives of the model log-density]]. It says that there is no published proof of asymptotic normality for the standard estimator and that the argument is similar to the one for the sliced case (Section 4.2, Remark 3). This note records only consistency, and states it with `rigor: heuristic` because the proof for the standard estimator is a sketch.
- The source calls the earlier result of Hyvärinen (2005) a "local consistency", because it established only that the objective is zero at the true parameter; it says that this is weaker than the consistency proved here (Section 4.1, Remark 1).
- The result is about the minimizer of the sample objective. It does not say that gradient descent on a network reaches that minimizer, and it makes no statement about the score at inputs far from the data.
