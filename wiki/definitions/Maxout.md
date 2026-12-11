---
type: definition
kind: object
family: activation
summary: "An activation function that takes the maximum over several affine functions of its input, with their weights and biases learned, introduced as a companion to dropout."
aliases: [Maxout unit]
axis: architecture
source: "[[goodfellow2013maxout]]"
locator: "Section 3"
formula: "h_i(x) = \\max_{j \\in [1, k]} \\left( w_{ij}^\\top x + b_{ij} \\right)"
smooth: no
monotone: no
bounded: no
positively-homogeneous: no
polynomial: no
gated: no
review: draft
---

**Maxout** is an activation function for feed-forward networks, introduced as a companion to dropout, whose units apply no fixed nonlinearity: a maxout hidden unit takes the maximum over $k$ affine functions of its input,

$$h_i(x) = \max_{j \in [1,k]} \left( w_{ij}^\top x + b_{ij} \right),$$

where $x \in \mathbb{R}^d$ is the input to the layer, $w_{ij} \in \mathbb{R}^d$ and $b_{ij}$ are the weight vector and the bias of the $j$-th affine component of unit $i$, and $k$ is the number of affine components. The weights and the biases are learned with the rest of the network, so the unit learns its own activation function: it is piecewise linear and convex, and a single unit can be read as a piecewise linear approximation to an arbitrary convex function. In a convolutional network the maximum is taken over $k$ affine feature maps, pooling across channels.

```quote
The maxout model is simply a feed-forward achitecture, such as a multilayer perceptron or deep convolutional neural network, that uses a new type of activation function: the maxout unit. Given an input $x\in\mathbb{R}^{d}$ ($x$ may be $v$, or may be a hidden layer’s state), a maxout hidden layer implements the function

$$h_{i}(x)=\max_{j\in[1,k]}z_{ij}$$

where $z_{ij}=x^{T}W_{\cdots ij}+b_{ij}$, and $W\in\mathbb{R}^{d\times m\times k}$ and $b\in\mathbb{R}^{m\times k}$ are learned parameters. In a convolutional network, a maxout feature map can be constructed by taking the maximum across $k$ affine feature maps (i.e., pool across channels, in addition spatial locations). [...] A single maxout unit can be interpreted as making a piecewise linear approximation to an arbitrary convex function.
```

> [!notation]
> - $h_i$ — the output of maxout unit $i$ on the input $x$.

## Remarks

- The source collects the parameters of a maxout layer in a tensor `W` of size $d \times m \times k$ and a matrix `b` of size $m \times k$, and writes the affine component as `z_ij`; this note writes $w_{ij}$ and $b_{ij}$ for the weight vector and the bias of one component.
- The activation is not one fixed function: the weights and biases of every unit are learned, so the shape of the unit is learned too. The properties above describe that function class; a unit with two affine components of opposite slope can compute the absolute value, which decreases before it increases, and non-zero biases keep the unit from being positively homogeneous in general.
- The source observes that the only difference between a maxout unit and max pooling over rectified linear units is that the max over rectified units includes a constant zero, and reports that including that zero is harmful to optimization with dropout: on MNIST the best validation error of an MLP rises from 1.04% to over 1.2% when the zero is included.
