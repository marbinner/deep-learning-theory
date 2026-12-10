---
type: definition
kind: object
summary: A minimum of the training objective at which every per-sample gradient vanishes and every per-sample Hessian is positive semidefinite, the setting in which the linear stability of stochastic gradient descent is exact.
axis: objective
source: "[[mulayoff2024exact]]"
locator: "Definition 3"
review: draft
---

A twice differentiable minimum $\theta^\star$ of the training objective $\mathcal{L}$ is an **interpolating minimum** if the gradient of the loss on every training example vanishes there and every per-sample Hessian is positive semidefinite:

$$\nabla_\theta \ell_i(\theta^\star) = 0, \qquad H_i = \nabla_\theta^2 \ell_i(\theta^\star) \succeq 0, \qquad i = 1, \dots, n .$$

```quote
A twice differentiable minimum ${\boldsymbol{\theta}}^{*}$ is said to be interpolating if for each sample $i\in[n]$ the gradient ${\boldsymbol{g}}_{i}={\boldsymbol{0}}$ and the Hessian ${\boldsymbol{H}}_{i}$ is PSD.
```

## Remarks

- The source writes the per-example gradient as `g_i` and the per-example Hessian as `H_i`; the Hessian is written $H_i$ here, the wiki's Hessian $H$ of the training objective with the index of the example, and the gradient is written out as $\nabla_\theta \ell_i$ because the wiki uses the letter of the stochastic gradient for the batch gradient.
- The condition is stronger than being a minimum. At a minimum of the average loss only the average $\frac{1}{n}\sum_i \nabla_\theta \ell_i$ vanishes; here each per-example gradient vanishes, so every example is at a minimum of its own loss. The source reads the condition as the model fitting the training set perfectly, so that the minimum is also a minimum of every per-sample loss, and it introduces the condition as the common case of overparameterized training.
- The condition is on the objective at the point and not on how the point was reached: it says nothing about the algorithm, the initialization or the data.
- A minimum at which the per-sample gradients need not vanish but the per-sample Hessians are still positive semidefinite is what the source calls a regular minimum, a broader class for which it gives a related statement.