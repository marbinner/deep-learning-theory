---
type: definition
kind: object
summary: A fully connected network whose hidden layers each have at most m units, with an affine map followed by a pointwise activation in every layer.
axis: architecture
source: "[[park2020minimum]]"
locator: "Section 2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A **width-bounded feed-forward network** of input dimension $d$, output dimension $c$ and hidden width $m$ is a composition

$$f = A_L \circ \varphi \circ A_{L-1} \circ \cdots \circ \varphi \circ A_1 ,$$

where $A_l \colon \mathbb{R}^{m_{l-1}} \to \mathbb{R}^{m_l}$ is an affine map, $m_0 = d$, $m_L = c$, every hidden layer has $m_l \le m$ units, and $\varphi$ is one activation function applied to every entry. Its depth is $L$, the number of layers counting the output layer and not the input, and its width is the largest $m_l$ over the hidden layers $l = 1, \dots, L-1$. The definition fixes neither the activation nor the depth: a result that holds for a bounded width and an unbounded depth names the activation it uses as a separate condition.

> [!notation]
> - $A_l$ — the affine map of layer $l$.
> - $c$ — the output dimension, the number of entries of a label $y$.

```quote
Throughout this paper, we consider fully-connected neural networks that can be described as an alternating composition of affine transformations and activation functions. Formally, we consider the following setup: Given a set of activation functions $\Sigma$, an $L$-layer neural network $f$ of input dimension $d_{x}$, output dimension $d_{y}$, and hidden layer dimensions $d_{1},\dots,d_{L-1}$ [...] is represented as

$\displaystyle f:=t_{L}\circ\sigma_{L-1}\circ\cdots\circ t_{2}\circ\sigma_{1}\circ t_{1},$

(1)

where $t_{\ell}:\mathbb{R}^{d_{\ell-1}}\rightarrow\mathbb{R}^{d_{\ell}}$ is an affine transformation and $\sigma_{\ell}$ is a vector of activation functions: [...] We define the width $w$ of $f$ as the maximum over $d_{1},\dots,d_{L-1}$.
```

## Remarks

- The source writes the input dimension as `d_x`, the output dimension as `d_y` and the width as `w`; this wiki writes $d$, $c$ and $m$. The source's `w` is not the weight vector $w$.
- The source allows a different activation in each layer, drawn from a set $\Sigma$; the definition above takes one activation, which is the case of every result on the page. A network with two activations is a condition of its own.
- A [[multilayer perceptron]] is a width-bounded network with biases and a linear output layer; a [[bias-free fully connected ReLU network]] is one with no biases and the ReLU activation.
