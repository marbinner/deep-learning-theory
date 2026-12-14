---
type: assumption
summary: Each feature of the input has its own stepsize in the gradient descent, and every stepsize is at most the inverse of the variance of that feature.
axis: algorithm
source: "[[heckel2020early]]"
locator: "Theorem 1"
review: draft
---

Gradient descent on the least squares objective is run with a stepsize $\eta_i > 0$ for each of the $d$ features of the input, started from $\theta^0 = 0$, and every stepsize is at most the inverse of the variance of its feature,

$$\eta_i \le \frac{1}{\sigma_i^2}, \qquad i = 1, \dots, d ,$$

where $\sigma_i^2$ is the variance of the $i$-th feature of the input distribution.

```quote
Here, the matrix $\mathbf{X}\in\mathbb{R}^{n\times d}$ contains the scaled training feature vectors $\frac{1}{\sqrt{n}}\mathbf{x}_{1},\ldots,\frac{1}{\sqrt{n}}\mathbf{x}_{n}$ as rows, and $\mathbf{y}=\frac{1}{\sqrt{n}}[y_{1},\ldots,y_{n}]$ are the corresponding scaled responses.
We initialize gradient descent with ${\bm{\theta}}^{0}=\bm{0}$ and iterate, for $t=1,2,\ldots$,
$${\bm{\theta}}^{t+1}={\bm{\theta}}^{t}-\frac{1}{2}\text{diag}(\bm{\eta})\nabla\hat{R}({\bm{\theta}}^{t}),$$
where $\text{diag}(\bm{\eta})$ is a diagonal matrix containing the stepsizes $\eta_{i}>0$ associated with each of the features as entries. Note that we allow for different stepsizes for all of the features.
```

## Remarks

- The stepsizes need not be equal. Giving each feature its own stepsize is what lets the source scale the speed at which the features are fitted (Proposition 1), and in the experiments of Section 4 the same idea is applied to the layers of a network rather than to its features.
- The bound is the condition Theorem 1 states; the source says nothing about what happens to the risk at or above it. What the source does say is that the minima of the U-shaped terms move earlier as the product $\eta_i\sigma_i^2$ grows, so the stepsizes set the speed at which each feature is fitted.
- The source states the bound for the linear model of Theorem 1. The two-layer network of Theorem 2 uses one stepsize for both layers, and its conditions are on the width and on the scales of the initialization instead.