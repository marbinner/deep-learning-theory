---
type: definition
kind: procedure
summary: A linear classifier whose weight vector is the average of the training inputs, each multiplied by its label and rescaled by the square root of the input dimension.
axis: algorithm
source: "[[mignacco2020role]]"
locator: "Section II.2, Eq. (20)"
review: draft
---

The **Hebbian classifier** of a training set $(x_i, y_i)_{i=1}^n$ with labels in $\{-1,1\}$ is the [[Linear predictor|linear predictor]] whose weight vector is

$$\hat w=\frac{\sqrt{d}}{n}\sum_{i=1}^{n} y_i\, x_i ,$$

so that a new input $x$ gets the label given by the sign of $\hat w^\top x$. It is computed in one pass over the data, with no optimization.

> [!notation]
> - $\hat w$ — the weight vector of the Hebbian classifier.

```quote
Consider indeed the weight vector averaged over the training samples, each multiplied by its label and rescaled by $\sqrt{d}$

$${\bf\hat{w}}_{\rm Hebb}=\frac{\sqrt{d}}{n}\sum_{\mu=1}^{n}y_{\mu}{\bf x}_{\mu}.$$

(20)
```

## Remarks

- The source calls it the Hebb estimator, after Hebb's rule: the weight of a coordinate grows with the labels and inputs that agree in sign.
- The factor $\sqrt{d}$ makes the overlap of $\hat w$ with the direction of the clusters converge to one in the high-dimensional limit.
- It is a classifier and not the minimizer of a loss, so a statement about it holds under this definition and not under [[Exact minimizer of the training objective]].
