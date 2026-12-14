---
type: definition
kind: object
summary: The model that predicts a label by a linear function of the input and fits its coefficients by least squares, with or without a ridge penalty.
axis: [architecture, objective]
implies: ["[[Linear predictor]]", "[[Squared loss]]"]
source: "[[hastie2022surprises]]"
locator: "Sections 2.1 and 2.2, Eqs. (2), (4) and (5)"
models: ["[[Linear regression]]"]
review: draft
---

Let the training data be $n$ pairs $(x_i, y_i)$, with inputs $x_i \in \mathbb{R}^p$ and labels $y_i \in \mathbb{R}$, collected as the rows of a matrix $X \in \mathbb{R}^{n \times p}$ and a vector $y \in \mathbb{R}^n$. **Linear regression** predicts the label of an input $x$ by the linear function $f(x; \theta) = x^\top \theta$, and fits the parameter vector $\theta \in \mathbb{R}^p$ by minimizing the squared error, with an optional $\ell_2$ penalty of strength $\lambda \ge 0$:

$$\hat\theta_\lambda = \arg\min_{\theta \in \mathbb{R}^p} \left\{ \lVert y - X\theta \rVert^2 + \lambda \lVert \theta \rVert^2 \right\} = (X^\top X + \lambda I)^{-1} X^\top y .$$

The case $\lambda = 0$ is ordinary **least squares**. If $X$ has full column rank, which requires $p \le n$, the least squares minimizer is unique and equals $(X^\top X)^{-1} X^\top y$. If $X$ has rank $n < p$, every vector in an affine set of dimension $p - n$ fits the data exactly, and the estimator is taken to be the [[minimum-norm least squares estimator]], the one of smallest norm. When $X$ has rank $n$ and $\lambda = 0$, the fitted values reproduce the labels, $X\hat\theta_0 = y$; this is **interpolation**.

```quote
$$\hat{\beta}_{\lambda}=\arg\min_{b\in\mathbb{R}^{p}}\bigg\{\frac{1}{n}\|y-Xb\|_{2}^{2}+\lambda\|b\|_{2}^{2}\bigg\}\,,$$ (5)

[...]

When $X$ has full column rank the min-norm least squares estimator reduces to $\hat{\beta}=(X^{T}X)^{-1}X^{T}y$, the usual least squares estimator. [...] If the design matrix has full row rank, which is generically the case for $p>n$, the min-norm estimator is an interpolator, namely $x_{i}^{T}\hat{\beta}=y_{i}$ for all $i\leq n$.
```

> [!notation]
> - $\hat\theta_\lambda$ — the ridge estimator with penalty $\lambda$; $\hat\theta_0$ is the least squares estimator.

## Remarks

- The display penalizes the squared error as written. When the squared error is instead averaged over the $n$ samples, as in Eq. (5) of [[hastie2022surprises]], the normal equations carry $n\lambda$ in place of $\lambda$ and the solution is $(X^\top X + n\lambda I)^{-1} X^\top y$.
- The intercept is absent: the inputs of [[hastie2022surprises]] have mean zero, and the paper notes that a non-zero mean of the covariates can be effectively compensated by an intercept. A constant is included by appending a coordinate that is one to every input, which raises $p$ by one.
- *Linear* describes the predictor, not the estimator: for fixed $X$, $\hat\theta_\lambda$ is a linear function of the labels $y$. This is what makes the bias and the variance of the estimator computable in closed form.
