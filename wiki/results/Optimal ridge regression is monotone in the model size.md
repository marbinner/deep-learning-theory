---
type: result
summary: For linear models that regress on a random projection of isotropic Gaussian inputs, ridge regression with the optimal penalty never gets worse in expectation when the model is made larger.
rigor: proved
kind: theorem
provenance: published
source: "[[nakkiran2021optimal]]"
locator: "Theorem 3"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Linear model with additive noise]]", "[[Linear regression (definition)]]", "[[Optimally tuned ridge penalty]]", "[[Exact minimizer of the training objective]]"]
independent-of: [initialization, regime]
excludes: ["[[Double descent]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let the inputs be [[isotropic Gaussian covariates]] in $\mathbb{R}^p$ and let the labels follow a [[linear model with additive noise]] in which the noise is Gaussian with variance $\sigma^2$. A model of size $d \le p$ multiplies each input by a random $d \times p$ matrix with orthonormal rows and fits ridge regression to the $n$ projected inputs. Let $\bar R$ be the expected test risk, averaged over the projection and the training set, and let $\hat\beta_d^{\mathrm{opt}}$ be the ridge estimator of [[Linear regression (definition)|linear regression]] on the projected inputs, the [[Exact minimizer of the training objective|exact minimizer]] of the penalized squared error, with the [[optimally tuned ridge penalty]]: the penalty $\lambda \ge 0$ that minimizes $\bar R$ for that $d$. Then for every $p$, every $d \le p$, every $n$, every $\sigma > 0$ and every coefficient vector,

$$\bar R\left(\hat\beta_{d+1}^{\mathrm{opt}}\right) \le \bar R\left(\hat\beta_d^{\mathrm{opt}}\right).$$

```quote
Theorem 3.

In the setting above, the expected test risk of the optimally-regularized model is monotonic in the model size $d$.

That is, for all $p\in\mathbb{N},\theta\in\mathbb{R}^{p},d\leq p,n\in\mathbb{N},\sigma>0$, we have

$$\overline{R}(\hat{\beta}^{\textup{opt}}_{d+1})\leq\overline{R}(\hat{\beta}^{\textup{opt}}_{d})$$
```

## Proof

In the source, Appendix A.2, along the lines of the proof for the sample size.

## Remarks

The source writes $p$ for the ambient dimension of the inputs and $d$ for the size of the model it learns, with $d \le p$ (Theorem 3 and the setting of Section 3); the inputs here are $\mathbb{R}^p$ and the projection is $d \times p$. The note keeps the source's symbols, so no exchange is needed; the wiki's [[Notation|notation]] has $d$ as the input dimension and $p$ as the number of parameters, which for a model that regresses on a projection of the inputs makes the projected inputs the input dimension.
