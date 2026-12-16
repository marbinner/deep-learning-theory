---
type: definition
kind: object
summary: A network with one hidden layer of linear units, whose output is the product of a readout vector and a first-layer matrix, with no factor in front of the sum and no biases.
axis: architecture
source: "[[lee2022surgical]]"
locator: "Section 3, Theoretical setup; Section 3.2"
models: ["[[Two-layer network]]"]
review: draft
---

A **two-layer linear network with an unnormalized readout** of width $m$ gives an input $x \in \mathbb{R}^d$ the output

$$f_{v,W}(x) = v^\top W x,$$

where $W \in \mathbb{R}^{m \times d}$ is the first-layer weight matrix, $v \in \mathbb{R}^{m}$ is the readout (second-layer weight vector), and there is no bias term.

> [!notation]
> - $v$ — the readout (second-layer weight vector) of the network.

```quote
Theoretical setup. We focus on regression, where our goal is to map inputs $x\in\mathbb{R}^{d}$ to outputs $y\in R$, and $l(y,\hat{y})=(y-\hat{y})^{2}$ is the squared loss. We consider two-layer networks $f_{v,B}(x)=v^{\top}\phi(Bx)$ where $v\in\mathbb{R}^{k}$, $B\in\mathbb{R}^{k\times d}$, and $\phi$ is an elementwise activation function such as ReLU. [...] We show that this can happen even in tuning two-layer linear networks (Kumar et al., 2022a), where $\phi$ is the identity map: for all $i$, $\phi(x)_{i}=x_{i}$.
```

## Remarks

- The source writes the width as `k`, the first-layer matrix as `B` and the activation as `\phi`; this note writes the width $m$, the matrix $W$ and takes the activation to be the identity, because the wiki reserves $B$ for the batch size and $k$ for an index or a count.
- This is the unnormalized version of the wiki's [[Two-layer linear network (definition)|two-layer linear network]], which includes a factor $1/\sqrt{m}$ in front of the sum. The class of functions is the same after rescaling the readout, but the gradient-flow dynamics depend on the parameterization, and this note follows the source's unnormalized parameterization.
- The definition fixes the architecture only; which layers are updated and from which initialization a result says separately.
