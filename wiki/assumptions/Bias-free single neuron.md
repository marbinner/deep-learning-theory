---
type: assumption
summary: "The single neuron has no bias term: its output is the activation of the inner product of a weight vector with the input."
axis: architecture
source: "[[yehudai2020learning]]"
locator: "Section 1"
implies: ["[[Learning a single neuron (definition)]]"]
models: ["[[Learning a single neuron]]"]
review: draft
---

The single neuron is $f_w(x) = \varphi(w^\top x)$: the pre-activation is the inner product of a weight vector $w \in \mathbb{R}^d$ with the input, with no added bias term. This is the case $b = 0$ of [[Learning a single neuron (definition)]].

```quote
In this paper, we focus on the simplest possible nonlinear neural network, composed of a single neuron, of the form $\mathbf{x}\mapsto\sigma(\mathbf{w}^{\top}\mathbf{x})$, where $\mathbf{w}$ is the parameter vector and $\sigma:\mathbb{R}\rightarrow\mathbb{R}$ is some fixed non-linear activation function.
```

## Remarks

- The source writes the input, weight and activation as `\mathbf{x}`, `\mathbf{w}` and `\sigma`; this wiki writes them $x$, $w$ and $\varphi$.
- The source of [[frei2020agnostic]] also uses the bias-free neuron throughout its main results, while [[guo2024agnostic]] allows the bias $b$ to be arbitrary.
