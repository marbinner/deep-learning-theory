---
type: definition
kind: quantity
summary: The expected squared distance between an estimator of the coefficient vector and its true value, conditional on the truth.
source: "[[ali2019continuous]]"
locator: "Section 4.1"
review: draft
---

Let the labels arise from a coefficient vector $\theta^\star \in \mathbb{R}^p$ and let $\hat\theta$ be an estimator computed from the training inputs $X$ and the labels $y$. The **estimation risk** of $\hat\theta$ is

$$R_{\mathrm{est}}(\hat\theta;\theta^\star) = \mathbb{E}\left[ \lVert \hat\theta - \theta^\star \rVert^2 \,\middle|\, \theta^\star \right],$$

the expected squared Euclidean distance between the estimate and the true coefficient vector, conditional on the truth. The expectation is over the labels, with the training inputs held fixed.

```quote
For an estimator $\hat{\beta}$ (i.e., measurable function of $X,y$), we define
its estimation risk (or simply, risk) as

$$\mathrm{Risk}(\hat{\beta};\beta_{0})=\mathbb{E}\big[\|\hat{\beta}-\beta_{0}\|_{2}^{2}\,\big|\,\beta_{0}\big].$$
```

> [!notation]
> - $R_{\mathrm{est}}$ — the estimation risk of an estimator, the quantity this note defines.

## Remarks

- The source writes the true coefficient vector as `\beta_{0}`; this note writes $\theta^\star$, as the wiki writes the truth. The source's `\mathrm{Risk}` is written $R_{\mathrm{est}}$ here, to keep it apart from the risk of a predictor.
- It is not the [[Out-of-sample prediction risk]]: that quantity is the quadratic form $\mathbb{E}[(\hat\theta-\theta^\star)^\top\Sigma(\hat\theta-\theta^\star)\mid\theta^\star]$, for an input with covariance $\Sigma$, while the estimation risk is $\mathbb{E}[\lVert\hat\theta-\theta^\star\rVert^2\mid\theta^\star]$, so one is not a multiple of the other in general. A bound on one does not bound the other in general, which is why the source proves its prediction-risk statements separately ([[ali2019continuous]], Section 4.2).
- The Bayes version of the risk averages over a prior on $\theta^\star$ as well, $\mathbb{E}\, R_{\mathrm{est}}(\hat\theta;\theta^\star)$; the source calls it the Bayes risk.
