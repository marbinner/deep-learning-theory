---
type: definition
kind: procedure
aliases: [Adaptive momentum-based SGD]
summary: "An online algorithm that keeps an exponential moving average of features of the gradient and steps along a function of it, as momentum, Adam and Muon do."
axis: algorithm
source: "[[jagannath2026highdimensional]]"
locator: "Definition 2.1, Examples 2.1 to 2.6"
review: draft
---

A **moving-average online algorithm** reads a fresh example at each step $t$ and updates a state $s_t$ and the parameters $\theta_t$ by

$$s_t = A\,s_{t-1} + (I - A)\,\psi(\theta_{t-1}; x_t, y_t), \qquad \theta_t = \theta_{t-1} - \eta\,\rho(s_t) .$$

The map $\psi$ computes features of the gradient of the loss on the example, the fixed diagonal matrix $A$ holds decay rates that are bounded below one, and the map $\rho$ turns the state into a search direction. The cases that the source covers are:

- [[Stochastic gradient descent (definition)|online SGD]]: $\psi$ is the gradient, $A = 0$ and $\rho$ is the identity;
- [[Stochastic gradient descent with momentum|SGD with momentum]]: $\psi$ is the gradient, and $\rho$ divides the state by one minus the decay rate;
- [[Adam]] without bias correction: $\psi$ is the gradient together with its entrywise square, and $\rho$ divides the first average, entry by entry, by the square root of the sum of the second average and a fixed positive constant;
- [[Muon]]: the parameters are a matrix with $d$ rows and a fixed number of columns, and $\rho$ multiplies the averaged gradient by the inverse square root of its regularized Gram matrix, or by a fixed number of Newton-Schulz steps in place of it;
- a different one of these in each layer.

```quote
We say that a learning algorithm $(\rho,\psi,B)$ is an adaptive, momentum-based SGD algorithm if $\psi$ and $\rho$ satisfy the following,
[...]
The map $\psi$ has the coordinate form $\psi_{\theta,i}(Y)=\Psi(\partial_{i}L(\theta,Y))$, $i\in[p]$, where $\Psi\in C^{2}(\mathbb{R};\mathbb{R}^{b})$ has at most quadratic growth.
```

> [!notation]
> - $s_t$ — the state of the algorithm at step $t$: the moving average of the gradient features.
> - $\psi$ — the map from the parameters and an example to the features of the gradient that are averaged.
> - $A$ — the diagonal matrix of the decay rates of the moving average.
> - $\rho$ — the map from the state to the search direction.

## Remarks

- Decoupled weight decay adds the gradient of a penalty to the search direction and stays in the framework (Remark 2.1).
- The definition asks $\rho$ to act block by block on the coordinates, with derivatives that are bounded on the scale of each block. This is why the constant under Adam's square root and the regularizer in Muon have to be positive and fixed (Eq. (2.3), Section 12).
- The source writes the state as `X_ℓ`, the matrix of decay rates as `B` and the learning rate as `δ`.
