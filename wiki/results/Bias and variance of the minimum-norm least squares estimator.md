---
type: result
summary: Under the linear model, the bias of the minimum-norm least squares estimator is the part of the signal the null space keeps and its variance is the trace of the pseudoinverse of the sample covariance against the input covariance.
rigor: proved
kind: lemma
provenance: published
source: "[[hastie2022surprises]]"
locator: "Lemma 1"
assumes: ["[[Linear model with additive noise]]", "[[Linear regression (definition)]]", "[[Minimum-norm least squares estimator]]"]
independent-of: [initialization, regime]
quantity: ["[[Out-of-sample prediction risk]]"]
uses: ["[[Pseudoinverse]]"]
models: ["[[Linear regression]]"]
review: draft
---

Under the [[linear model with additive noise]] with coefficient vector $\beta$ and label-noise variance $\sigma^2$, the [[minimum-norm least squares estimator]] $\hat\beta$ of [[Linear regression (definition)|linear regression]] has [[out-of-sample prediction risk]] $R_X(\hat\beta; \beta)$ whose two terms are

$$B_X(\hat\beta; \beta) = \beta^\top \Pi \Sigma \Pi \beta , \qquad V_X(\hat\beta; \beta) = \frac{\sigma^2}{n} \operatorname{tr}\left( \hat\Sigma^{+} \Sigma \right),$$

where $\hat\Sigma = X^\top X / n$ is the sample covariance of the design matrix $X$, $\Sigma$ is the covariance of the inputs, and $\Pi = I - \hat\Sigma^{+}\hat\Sigma$ is the projection onto the null space of $X$. Here $B_X$ is the bias of the estimator and $V_X$ its variance, the two terms of the [[out-of-sample prediction risk]]; the notation block below does not repeat them because they are defined in that note.

> [!notation]
> - $\hat\Sigma$ — the sample covariance of the training inputs, $X^\top X / n$, with $X$ the matrix whose rows are the training inputs.
> - $\Pi$ — the orthogonal projection onto the null space of $X$, $\Pi = I - \hat\Sigma^{+}\hat\Sigma$.
> - $V_X$ — the variance component of the risk in the source's notation.

```quote
Lemma 1. Under the model (1), (2), the min-norm least squares estimator (4) has bias and variance

$$B_{X}(\hat{\beta};\beta)=\beta^{T}\Pi\Sigma\Pi\beta\quad\text{and}\quad V_{X}(\hat{\beta};\beta)=\frac{\sigma^{2}}{n}{\sf Tr}(\hat{\Sigma}^{+}\Sigma),$$

where $\hat{\Sigma}=X^{T}X/n$ is the (uncentered) sample covariance of $X$, and $\Pi=I-\hat{\Sigma}^{+}\hat{\Sigma}$ is the projection onto the null space of $X$.
```

## Proof

In the source, by direct computation: the conditional mean of the estimator is $\hat\Sigma^{+}\hat\Sigma\beta$ and its conditional covariance is $\sigma^2 \hat\Sigma^{+}/n$, and the two expressions follow from the definitions of the bias and the variance.

## Remarks

- The source calls these expressions standard and gives no asymptotics here; its Lemma 1 holds at every finite $n$ and $p$. The limits as the sample size and the number of parameters grow together with their ratio held fixed are computed later in the paper, and are collected in [[Asymptotic risk of minimum-norm least squares with isotropic features]].
- The bias is the part of $\beta$ that the null space of $X$ keeps, measured in the metric of $\Sigma$: when $X$ has full column rank, $\Pi = 0$ and the estimator is unbiased.
- The source writes the sample covariance as `\hat{\Sigma}=X^{T}X/n`, the projection as `\Pi=I-\hat{\Sigma}^{+}\hat{\Sigma}` and the trace as `${\sf Tr}`.