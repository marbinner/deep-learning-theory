---
type: definition
kind: object
summary: A network whose layers are all linear, so that it computes a linear map that is a product of its weight matrices.
axis: architecture
source: "[[saxe2013exact]]"
locator: "Section 1"
models: ["[[Deep linear network]]"]
review: draft
---

A **deep linear network** of depth $L$ is the map

$$f(x;\theta) = W^{(L)} W^{(L-1)} \cdots W^{(1)} x ,$$

where $x \in \mathbb{R}^d$ is the input, $W^{(l)} \in \mathbb{R}^{m_l \times m_{l-1}}$ is the weight matrix of layer $l$, $m_0 = d$ and $m_L = c$, and $\theta$ is the collection of all entries of the $L$ matrices. Biases are left out.

The map is linear in $x$, so depth adds no expressive power: the product $W^{(L)}\cdots W^{(1)}$ is a single matrix. The training loss is still not convex in $\theta$ for $L \ge 2$, and it is a polynomial of degree $2L$ in the entries.

```quote
We begin by analyzing learning in a three layer network (input, hidden, and output) with linear activation functions (Fig 1). [...] The input-output map of the network is $y={W^{32}}{W^{21}}x$. [...] where $\lambda$ is a small learning rate. As long as $\lambda$ is sufficiently small, we can take a continuous time limit to obtain the dynamics, [...] Because of its linearity, the input-output map of a deep linear network can always be rewritten as a shallow network. [...] Indeed, the training error, as a function of the network weights, is non-convex [...]
```

> [!notation]
> - $c$ — the output dimension, the number of entries of a label $y$.

## Remarks

- The sources count depth in two ways. [[saxe2013exact]] counts the input layer among the layers, so a network with that many layers has one fewer weight matrix, which is this note's $L$. [[arora2019convergence]] counts weight matrices, which is also this note's $L$.
- With $L = 2$ the network has input, hidden layer and output, and the source calls it a three-layer network; with $L = 1$ it is a linear predictor.
