---
type: notation
summary: Symbols for the sizes of a learning problem, its data, the model being trained, and kernels.
---

## Sizes

- $n$ — the number of training examples.
- $d$ — the input dimension.
- $p$ — the number of trainable parameters.
- $m$ — the width: the number of units in a hidden layer, or the number of features of a model that is linear in its features. $m_l$ is the width of layer $l$, with $m_0 = d$.
- $L$ — the depth: the number of layers, counting the output layer and not the input.

## Data

- $x$ — an input, a vector in $\mathbb{R}^d$. $x_i$ is the $i$-th training input and $x'$ is a second input.
- $y$ — a label. $y_i$ is the label of $x_i$. In a matrix formula, $y$ is the vector of the $n$ training labels.
- $X$ — the matrix of the training inputs, in $\mathbb{R}^{n \times d}$: row $i$ is $x_i^\top$.
- $S$ — the training sample: the $n$ pairs $(x_i, y_i)$.
- $\mathcal{X}$ — the input space: the set that the inputs come from.
- $\mathcal{Y}$ — the label space: the set that the labels come from.
- $\mathcal{D}$ — the distribution of the data: an example $(x, y)$ is a draw from $\mathcal{D}$.
- $\Sigma$ — the covariance matrix of the inputs.
- $f^\star$ — the target function: what the labels are, up to noise.
- $\sigma$ — a standard deviation, with $\sigma^2$ the variance: that of the label noise, unless a subscript names another quantity.

## Models

- $\theta$ — all trainable parameters, as one vector in $\mathbb{R}^p$. $\theta_0$ is their value at initialization and $\theta_t$ their value at time $t$.
- $f(x; \theta)$ — the output of the model with parameters $\theta$ on the input $x$. $f$ alone is the function that the model computes.
- $\mathcal{F}$ — the function class: the set of functions that the model can compute.
- $W^{(l)}$ — the weight matrix of layer $l$, in $\mathbb{R}^{m_l \times m_{l-1}}$.
- $b^{(l)}$ — the bias vector of layer $l$.
- $w$ — the weight vector of one unit, or of a linear predictor. $w_j$ is that of unit $j$.
- $l$ — the index of a layer, from $1$ to $L$. It is written above the symbol, in parentheses.
- $\varphi$ — the activation function. Applied to a vector, it acts on each entry.

With these symbols, a fully connected network is

$$f(x; \theta) = W^{(L)} \varphi\bigl( W^{(L-1)} \cdots \varphi\bigl( W^{(1)} x + b^{(1)} \bigr) \cdots + b^{(L-1)} \bigr) + b^{(L)} ,$$

and $\theta$ collects the entries of every $W^{(l)}$ and $b^{(l)}$.

## Kernels

- $K(x, x')$ — a kernel: a symmetric, positive semi-definite function of two inputs. $K(X, X)$ is the $n \times n$ matrix of its values on the training inputs.
- $\mathcal{H}$ — the reproducing kernel Hilbert space of a kernel.
- $\Theta(x, x')$ — the neural tangent kernel in the limit of infinite width.
- $\hat\Theta$ — the neural tangent kernel of a network of finite width at its current parameters: $\hat\Theta_t(x, x') = \nabla_\theta f(x; \theta_t)^\top \nabla_\theta f(x'; \theta_t)$.
