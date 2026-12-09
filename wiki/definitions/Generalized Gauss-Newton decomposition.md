---
type: definition
kind: object
summary: The writing of the Hessian of a composite loss as a sum of a second moment matrix of the model output and a term with the second derivative of the model output.
axis: objective
source: "[[sagun2017empirical]]"
locator: "Section 2.2"
review: draft
---

Let the loss be a convex function of the output of a model, the objective being the average of the losses of the training examples. Its **generalized Gauss-Newton decomposition** writes the Hessian of the loss as a sum of two matrices,

$$\nabla^2 \mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n} \left[\sqrt{\ell_i''(f_i(\theta))}\,\nabla_\theta f_i(\theta)\right]\left[\sqrt{\ell_i''(f_i(\theta))}\,\nabla_\theta f_i(\theta)\right]^\top + \frac{1}{n}\sum_{i=1}^{n} \ell_i'(f_i(\theta))\, \nabla_\theta^2 f_i(\theta) ,$$

where the first term is positive semi-definite and the second carries the sign of the first derivative of the loss. The first term is a second moment matrix: a sum of $n$ rank-one matrices whose columns are the gradients of the model output with respect to the parameters, scaled by the square root of the second derivative of the loss.

```quote
The gradient and the Hessian of the loss for a given example are given by [...] $\displaystyle\nabla^{2}\ell(f(w))$ $\displaystyle=\ell^{\prime\prime}(f(w))\nabla f(w)\nabla f(w)^{T}+\ell^{\prime}(f(w))\nabla^{2}f(w)$ [...] In order to study its spectrum, we will describe how the Hessian can be decomposed into two meaningful matrices
```

## Remarks

- The first term has rank at most $n$, so when the model has $p$ parameters with $p > n$ the decomposition leaves at least $p - n$ eigenvalues to the second term alone. [[sagun2017empirical]] reads this as the reason for the bulk of eigenvalues near zero.
- The two terms are what [[papyan2018full]] and [[papyan2019measurements]] write as two matrices, the second of which carries the outliers of the Hessian spectrum; in their notation that second matrix is the one with the gradient factors above.
- Dropping the second term is an approximation, not an identity. The condition under which [[sagun2017empirical]] says it may be dropped is that the loss derivative $\ell_i'(f_i(\theta))$ and the Hessian of the model output $\nabla_\theta^2 f_i(\theta)$ are not correlated; and [[papyan2018full]] reports that the term is never negligible next to the first in the networks it measures, the opposite sometimes being correct.
- The decomposition is of the loss of a scalar output. For a vector output, as in a classifier with one logit per class, [[papyan2019measurements]] applies the same idea to the Hessian of the multinomial logistic loss and obtains a different pair of terms.