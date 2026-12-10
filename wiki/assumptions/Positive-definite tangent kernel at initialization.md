---
type: assumption
aliases: [Positive-definite tangent kernel, Full-rank tangent kernel at initialization]
summary: The matrix of the tangent kernel on the training inputs, evaluated at the initialization, is positive definite, so its smallest eigenvalue is positive.
axis: [initialization, data]
source: "[[liu2022loss]]"
locator: "Section 4.1, Theorem 2"
review: draft
---

The $n \times n$ matrix $\hat\Theta_0$ of the tangent kernel of the model on the training inputs, evaluated at the initial parameters $\theta_0$, is positive definite:

$$\lambda_{\min}(\hat\Theta_0) > 0 .$$

```quote
Given a point ${\mathbf{w}}_{0}\in\mathbb{R}^{m}$, suppose the tangent kernel matrix $K({\mathbf{w}}_{0})$ is strictly positive definite, i.e., $\lambda_{0}:=\lambda_{min}(K({\mathbf{w}}_{0}))>0$.
```

## Remarks

- The source writes the matrix `K(w_0)` and its smallest eigenvalue `λ_0`; the wiki writes $\hat\Theta_0$, the tangent kernel of a model of finite size at its initial parameters, and $\lambda_{\min}$.
- It is a condition on the initialization and on the data together, because the matrix is computed on the training inputs: an initialization can be positive definite for one sample and not for another.
- An under-parameterized system cannot meet it for every label vector, since its tangent kernel has rank below $n$; this is how [[liu2022loss]] argue that the condition selects the over-parameterized setting. A wide network at a random initialization meets it with high probability when the training data are not degenerate.
- It is a different condition from [[Distinct inputs for a positive-definite tangent kernel]], which is about the kernel of the infinite-width limit.
