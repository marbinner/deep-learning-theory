---
type: definition
kind: object
summary: A two-layer network with ReLU units, an unregularized hidden bias in every unit and an unregularized output bias, whose number of units is unbounded.
axis: architecture
models: ["[[Two-layer network]]"]
source: "[[savarese2019infinite]]"
locator: "Section 2, Eqs. (1) and (2)"
review: draft
---

A **two-layer ReLU network with a free hidden bias** of width $k$ gives an input $x \in \mathbb{R}^d$ the output

$$h_\theta(x)=\sum_{i=1}^{k} w_i^{(2)} \bigl[ \langle w_i^{(1)}, x \rangle + b_i^{(1)} \bigr]_+ + c,$$

where $w_i^{(1)} \in \mathbb{R}^d$ and $b_i^{(1)} \in \mathbb{R}$ are the weights and the bias of hidden unit $i$, $w_i^{(2)} \in \mathbb{R}$ is its output weight, and $c \in \mathbb{R}$ is the output bias. The activation is the ReLU, the positive part of its argument. The number $k$ of units is any natural number, and the hidden biases and the output bias are not part of the parameter cost. The network is the one the wiki calls a [[Two-layer network (definition)|two-layer network]], with an unnormalized readout and with biases.

> [!notation]
> - $c$ — the output bias of the network, which is not regularized.
> - $h_\theta(x)$ — the output of the network with parameters $\theta$ on the input $x$.

```quote
We consider 2-layer networks, with a single hidden layer consisting of an unbounded number of rectified linear units (ReLUs), defined by:

$$h_{\theta}({\mathbf{x}})=\sum_{i=1}^{k}w^{(2)}_{i}\left[{\left\langle{{\mathbf{w}}^{(1)}_{i}},{{\mathbf{x}}}\right\rangle+b^{(1)}_{i}}\right]_{+}+b^{(2)}$$

(1)

over ${\mathbf{x}}\in\mathbb{R}^{d}$, where ${\mathbf{w}}^{(1)}_{i}$ are the rows of $W^{(1)}$ and

$$\theta\in\Theta_{2}=\left\{\theta=\left(k,W^{(1)},{\mathbf{b}}^{(1)},{\mathbf{w}}^{(2)},b^{(2)}\right)~\right|\\
\left.k\in\mathbb{N},W^{(1)}\in\mathbb{R}^{k\times d},{\mathbf{b}}^{(1)}\in\mathbb{R}^{k},{\mathbf{w}}^{(2)}\in\mathbb{R}^{k},{\mathbf{b}}^{(2)}\in\mathbb{R}\right\}$$
```

## Remarks

- The bias of a hidden unit is what makes the class of functions rich: the source says that removing it or regularizing it would substantially change the definitions and results (footnote 2 of Section 2). The output bias can be removed without changing the results there, because a unit with an infinitely large bias and an infinitesimally small output weight simulates it at no cost.
- The source writes the width as `k`, the first-layer weights as `\mathbf{w}^{(1)}_{i}` and the biases as `\mathbf{b}^{(1)}` and `b^{(2)}`; this note writes the width $k$ as well, the weights $w_i^{(1)}$, the hidden biases $b_i^{(1)}$ and the output bias $c$, following the wiki's notation.
- The same network appears with other readout scalings in the wiki: [[Two-layer ReLU network (definition)]] puts $1/\sqrt{m}$ in front of the sum, and [[Two-layer ReLU network with an unnormalized readout]] has no bias. The representation cost depends on the parameterization, so a result names the one it uses.