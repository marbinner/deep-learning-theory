---
type: definition
kind: object
summary: A bias-free fully connected network that is a stack of hidden layers, each scaled by the inverse square root of its width, with a linear output layer.
axis: architecture
source: "[[du2019gradient]]"
locator: "Section 3.3, Equation (2)"
review: draft
---

A **fully connected network with a width-normalized activation** has $L$ layers: $L-1$ hidden layers of equal width $m$ and a linear output layer. Its state is $x^{(0)} = x$ for an input $x \in \mathbb{R}^d$, and for $l = 1, \dots, L-1$,

$$x^{(l)} = \sqrt{\frac{\kappa_\varphi}{m}}\, \varphi\bigl(W^{(l)} x^{(l-1)}\bigr), \qquad f(x; \theta) = a^\top x^{(L-1)},$$

where $W^{(l)} \in \mathbb{R}^{m \times m}$ for $l \ge 2$, $W^{(1)} \in \mathbb{R}^{m \times d}$, $a \in \mathbb{R}^m$ is the output layer, $\theta$ collects the entries of the $W^{(l)}$ and of $a$, and $\varphi$ acts entrywise. There are no biases. The scaling $\kappa_\varphi$ normalizes the state at initialization,

$$\kappa_\varphi = \Bigl(\mathbb{E}\bigl[\varphi(\cdot)^2\bigr]\Bigr)^{-1}.$$

> [!notation]
> - $\kappa_\varphi$ — the normalization constant of the activation, the inverse of the second moment of $\varphi$ at a standard normal argument.
> - $a$ — the weights of the linear output layer, a vector in $\mathbb{R}^m$.

```quote
Multilayer fully-connected neural networks:
Let $\mathbf{x}\in\mathbb{R}^{d}$ be the input, $\mathbf{W}^{(1)}\in\mathbb{R}^{m\times d}$ is the first weight matrix, $\mathbf{W}^{(h)}\in\mathbb{R}^{m\times m}$ is the weight at the $h$-th layer for $2\leq h\leq H$, $\mathbf{a}\in\mathbb{R}^{m}$ is the output layer and $\sigma\left(\cdot\right)$ is the activation function. [...] We define the prediction function recursively (for simplicity we let $\mathbf{x}^{(0)}=\mathbf{x}$).

$\displaystyle\mathbf{x}^{(h)}$
$\displaystyle=\sqrt{\frac{c_{\sigma}}{m}}\sigma\left(\mathbf{W}^{(h)}\mathbf{x}^{(h-1)}\right),1\leq h\leq H$

$\displaystyle f(\mathbf{x},\mathbf{\theta})$
$\displaystyle=\mathbf{a}^{\top}\mathbf{x}^{(H)}.$
```

## Remarks

- The source counts its depth as $H$, the number of hidden layers, and lets the output layer stand outside it. This wiki counts the depth as $L$, the number of layers including the output layer, so the source's $H$ is $L - 1$ here and the last hidden layer is layer $L - 1$.
- The source writes the activation as `\sigma` and its normalization constant as `c_{\sigma}`; here they are $\varphi$ and $\kappa_\varphi$.
- The width is the same in every hidden layer, and the hidden layers are square, which the source says is for simplicity and not difficult to generalize (Section 3.3).
- The initial parameters are drawn independently from a standard normal distribution: every entry of every $W^{(l)}$ and every entry of $a$ (Section 3.3). That is the initialization of [[Standard Gaussian initialization of a width-normalized network]].
