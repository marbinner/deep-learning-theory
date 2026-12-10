---
type: definition
kind: quantity
summary: Minus one over twice the learning rate times the trace of the matrix logarithm of the identity minus half the learning rate times the Hessian, a regularizer that grows with every Hessian eigenvalue.
source: "[[damian2021label]]"
locator: "Section 2.2, Eq. (1)"
review: draft
---

For a training objective $\mathcal{L}$ with Hessian $\nabla_\theta^2 \mathcal{L}(\theta)$ and a learning rate $\eta$, the **sharpness-penalizing regularizer** of label-noise stochastic gradient descent is

$$\mathcal{R}(\theta) = -\frac{1}{2\eta} \operatorname{tr} \log \left( I - \frac{\eta}{2} \nabla_\theta^2 \mathcal{L}(\theta) \right),$$

where $\log$ is the matrix logarithm and $I$ the identity matrix. In terms of the eigenvalues of the Hessian it is the sum over them of one quarter of the eigenvalue plus the learning rate over sixteen times its square, and so on, which grows with every eigenvalue and penalizes the larger ones more.

> [!notation]
> - $\mathcal{R}(\theta)$ — the sharpness-penalizing regularizer of label-noise stochastic gradient descent at the parameters $\theta$.

```quote
For $L,\sigma^{2},B,\eta$ as defined above, we define the implicit regularizer $R(\theta)$, the effective regularization parameter $\lambda$, and the regularized loss $\tilde{L}(\theta)$:

$\displaystyle R(\theta)=-\frac{1}{2\eta}\tr\log\left(1-\frac{\eta}{2}\nabla^{2}L(\theta)\right),$

$\displaystyle\lambda=\frac{\eta\sigma^{2}}{B},$

$\displaystyle\tilde{L}(\theta)=L(\theta)+\lambda R(\theta).$
```

## Remarks

- The source writes the training objective as `L`; this wiki writes $\mathcal{L}$, because $L$ is the depth of a network.
- The definition needs every eigenvalue of the Hessian to be below $2/\eta$ for the logarithm to be real; the source's learning-rate condition gives that bound.
- In the limit of a small learning rate, $\mathcal{R}(\theta)$ tends to a quarter of the trace of the Hessian, which is the regularizer of [[blanc2020implicit]] near a global minimizer. As the learning rate approaches twice the reciprocal of the largest eigenvalue, a normalized version of it approaches the spectral norm of the Hessian.