---
type: definition
kind: quantity
summary: The largest eigenvalue of the Hessian of the training objective at a point of parameter space.
aliases: [Sharpness of the training loss]
source: "[[cohen2021gradient]]"
locator: "Section 1, footnote 2"
review: draft
---

For a twice differentiable training objective $\mathcal{L}$ with Hessian $H = \nabla_\theta^2 \mathcal{L}(\theta)$ at a point $\theta$ of parameter space, the **sharpness** at $\theta$ is the largest eigenvalue of $H$:

$$\lambda_{\max}\bigl(H(\theta)\bigr).$$

```quote
In the literature, the term “sharpness” has been used to refer to a variety of quantities, often connected to generalization (e.g. Keskar et al. (2016)). In this paper, “sharpness” strictly means the maximum eigenvalue of the training loss Hessian. We do not claim that this quantity has any connection to generalization.
```

## Remarks

- The quantity and its name are used across the literature in several ways. This wiki's definition is the one of [[cohen2021gradient]], which is the one the notes on this subject use; their `shows` of [[Progressive sharpening]] and `excludes` of [[Hessian spectrum]] are statements about it.
- The largest eigenvalue is taken over the whole Hessian, with respect to every parameter. A block of it, a Gauss-Newton approximation or a Hessian-vector product is a different operator ([[The full Hessian, not a block of it or a Gauss-Newton approximation]]).
- The definition says what is measured at a point; it does not say that a large value predicts anything. [[cohen2021gradient]] state in the quoted passage that they do not claim a connection with generalization, and neither [[Sharpness rises throughout gradient descent training on CIFAR-10]] nor the spectra of [[foret2021sharpness]] measure a relation between the sharpness and generalization.
- The value depends on the loss by the factor in front of the loss, so this page states the definition for the objective as it is written; the source does not discuss the factor. For the quadratic $\frac{1}{2}\theta^\top A\theta$ with $A$ a symmetric matrix, the sharpness is $\lambda_{\max}(A)$.

> [!notation]
> - $A$ — the Hessian of the quadratic objective, a symmetric matrix.
- Under [[Gradient descent (definition)|gradient descent]] at a fixed step size $\eta$ the sharpness enters the stability of the step through the threshold $2/\eta$ ([[Sharpness below the stability threshold]], [[Edge of stability]]).
- The largest eigenvalue is a function of the point at which the Hessian is evaluated, and at a point where the largest eigenvalue is unique it is differentiable, with its gradient the third derivative of the loss along the top eigenvector ([[Gradient of the sharpness is the third derivative along the top eigenvector]]).