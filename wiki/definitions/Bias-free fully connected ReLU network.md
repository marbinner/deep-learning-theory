---
type: definition
kind: object
aliases: [Fully connected ReLU network without biases]
summary: A network that alternates weight matrices with the ReLU activation, with no bias terms and a linear last layer.
axis: architecture
source: "[[malach2020proving]]"
locator: "Section 2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A **bias-free fully connected ReLU network** of depth $L$ is the map

$$f(x;\theta) = W^{(L)} \varphi\bigl(W^{(L-1)} \cdots \varphi\bigl(W^{(1)} x\bigr)\cdots\bigr),$$

where $x \in \mathbb{R}^d$ is the input, $W^{(l)} \in \mathbb{R}^{m_l \times m_{l-1}}$ is the weight matrix of layer $l$ with $m_0 = d$, and $\varphi$ is the ReLU activation, the positive part of its argument, applied to each entry. The last layer is linear, and no layer has a bias.

```quote
We further focus on networks with the ReLU activation, $\sigma(x)=\max\{x,0\}$. We define a network $G:\mathbb{R}^{d}\to\mathbb{R}$ of depth $l$ [...] We consider all layers of the network to be of the same width for convenience of notations. Our results can easily be extended to cases where the size of the layers differ. [...] $n$ in the following way:

$$G(x)=G^{(l)}\circ\dots\circ G^{(1)}(x)$$

Where we have: • $G^{(1)}(x)=\sigma(W^{G(1)}x)$ for $W^{G(1)}\in\mathbb{R}^{d\times n}$. • $G^{(i)}(x)=\sigma(W^{G(i)}x)$ for $W^{G(i)}\in\mathbb{R}^{n\times n}$, for every $1<i<l$. • $G^{(l)}(x)=W^{G(l)}x$ for $W^{G(l)}\in\mathbb{R}^{n\times 1}$
```

## Remarks

- The source takes one width for all hidden layers and a scalar output. The definition allows a width for each layer.
- The source writes a weight matrix with its rows for the inputs of the layer, as in `\mathbb{R}^{d\times n}`. Here the rows are for its outputs, as everywhere in the wiki.
