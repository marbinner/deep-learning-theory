---
type: definition
kind: object
aliases: [Piecewise linear neural network]
summary: "A feed-forward network whose activation is piecewise linear with a fixed number of pieces and whose output unit is linear."
axis: architecture
source: "[[bartlett2019nearly]]"
locator: "Section 1.3"
review: draft
---

A **piecewise linear network** is a feed-forward network whose units are arranged in layers $1, \dots, L$. Each unit applies an activation $\varphi$ to an affine function of the outputs of the units in earlier layers, with a weight on each incoming edge and a bias; the output unit is linear, so the network returns a real number. The activation $\varphi$ is piecewise linear with a fixed number of pieces: its domain is a union of intervals on each of which $\varphi$ is affine. A ReLU network is the case in which the activation is the rectified linear unit, with two pieces. The network has $p$ parameters, all its weights and biases, and $U$ computation units, the units other than the input nodes; the output unit is one of them. For binary classification the class of functions it computes is the class of signs of its real-valued outputs.

```quote
A neural network is defined by an activation function $\psi:\Re\rightarrow\Re$, a directed acyclic graph, and a set of parameters: a weight for each edge of the graph, and a bias for each node of the graph. [...] For layers $1,\ldots,L-1$, the output of $u$ is $\psi(w^{\top}x+b)$. For the output layer, we replace $\psi$ with the identity, so the output is simply $w^{\top}x+b$. [...] A piecewise linear function is a piecewise polynomial function in which each $f_{i}$ is linear. [...] Since we consider VC-dimension, we will always take the sign of the output of the network, to make the output lie in $\{0,1\}$ for binary classification.
```

> [!notation]
> - $U$ — the number of computation units of a network, the units other than the input nodes; the output unit is one of them.

## Remarks

- The source writes the activation as `\psi`, the number of parameters as `W`, the number of computation units as `U` and the number of layers as `L`; here the activation is $\varphi$, the number of parameters is $p$ and the other two keep their letters. The source writes `p` for the number of pieces of the activation; here the piece count is a fixed constant and no letter is given to it.
- The source allows any directed acyclic graph whose units see only earlier layers, not only a fully connected one; the definition above keeps that generality.
- The output unit is linear in the source, so the sign of the output is a binary classifier; a network whose last layer also has a non-linearity is outside this definition.