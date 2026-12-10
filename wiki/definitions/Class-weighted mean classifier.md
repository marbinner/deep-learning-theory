---
type: definition
kind: procedure
axis: algorithm
summary: The linear classifier whose weight vector is the average of the training inputs, each multiplied by its label, which is the sample mean of the two class means.
source: "[[schmidt2018adversarially]]"
locator: "Theorem 5"
review: draft
---

The **class-weighted mean classifier** is the linear classifier

$$\hat w = \frac{1}{n}\sum_{i=1}^{n} y_i x_i, \qquad f_{\hat w}(x) = \mathrm{sign}\bigl(\hat w^\top x\bigr),$$

fitted to the training sample $S = \{(x_i, y_i)\}_{i=1}^n$ with labels in $\{\pm 1\}$. The weight vector is the difference between the sample means of the two classes, up to the factor of one half, and it is computed in one pass over the data, with no optimization.

> [!notation]
> - $\mathrm{sign}$ — the sign function, applied to a vector coordinate by coordinate: $+1$ for a positive entry, $-1$ for a negative one.

```quote
Let $(x_{1},y_{1}),\ldots,(x_{n},y_{n})$ be drawn i.i.d. from a $(\theta^{\star},\sigma)$-Gaussian model with $\lVert\theta^{\star}\rVert_{2}=\sqrt{d}$ and $\sigma\leq c_{1}d^{\nicefrac{{1}}{{4}}}$.
Let $\widehat{w}\in\mathbb{R}^{d}$ be the weighted mean vector $\widehat{w}=\frac{1}{n}\sum_{i=1}^{n}y_{i}x_{i}$.
```

## Remarks

- The source writes the estimator as `\widehat{w}`; this note keeps $\hat w$, the wiki's mark for a quantity computed from the sample, and $f_{\hat w}$ for the classifier it defines.
- The estimator has no penalty and no initialization, and its only hyperparameter is the number of samples, so a result about it is independent of the objective and of the initialization.
- It is the estimator that makes the Gaussian lower bound nearly tight: the source shows that it is robust with 1% error from a number of samples of order the perturbation radius squared times the square root of the dimension, which is the lower bound up to the logarithm.
