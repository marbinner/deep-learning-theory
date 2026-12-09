---
type: definition
kind: quantity
aliases: [Prediction risk conditional on the training inputs]
summary: The expected squared error of a linear predictor on a new input, measured against the true linear signal and conditional on the training inputs.
source: "[[hastie2022surprises]]"
locator: "Section 2.1"
models: ["[[Linear regression]]"]
review: draft
---

Let the labels follow a [[linear model with additive noise]] with coefficient vector $\beta$, and let $\hat\beta$ be an estimator computed from the training inputs $X$ and the labels. Its **out-of-sample prediction risk** is

$$R_X(\hat\beta; \beta) = \mathbb{E}\left[ \left( x_0^\top \hat\beta - x_0^\top \beta \right)^2 \,\middle|\, X \right],$$

where $x_0$ is a new input, drawn from the distribution of the training inputs and independent of them. The training inputs are held fixed; the expectation is over $x_0$ and the label noise.

## Remarks

The risk splits into a squared bias and a variance, $R_X = \mathcal{B}_X + \mathcal{V}_X$, with

$$\mathcal{B}_X(\hat\beta; \beta) = \left\lVert \mathbb{E}(\hat\beta \mid X) - \beta \right\rVert_\Sigma^2, \qquad \mathcal{V}_X(\hat\beta; \beta) = \operatorname{tr}\left[ \operatorname{Cov}(\hat\beta \mid X)\, \Sigma \right],$$

where $\Sigma$ is the covariance of the inputs and $\lVert v \rVert_\Sigma^2 = v^\top \Sigma v$.

> [!notation]
> - $v$ — any vector in $\mathbb{R}^p$.
