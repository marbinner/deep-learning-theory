---
type: definition
kind: object
summary: A network whose output is the fixed point of one layer applied repeatedly with shared weights, equivalent to an infinite-depth weight-tied network.
axis: architecture
source: "[[bai2019deep]]"
locator: "Abstract and Section 3, Eq. (2)-(4)"
review: draft
---

A **deep equilibrium model** (DEQ) is a network whose output is a fixed point of one layer,

$$z^\star = f_\theta(z^\star; x),$$

where $x$ is the input, $\theta$ the parameters of the layer, and $z^\star$ the equilibrium hidden state. The layer is applied repeatedly with the same weights, so the model is the limit of the weight-tied iteration $z^{[i+1]} = f_\theta(z^{[i]}; x)$ as the number of iterations grows, and the output does not depend on the number of iterations once the fixed point is reached. The forward pass is any procedure that solves the fixed-point equation, and the backward pass differentiates through the equation rather than through the iterations.

> [!notation]
> - $z$ — the hidden state of the equilibrium layer; $z^\star$ is its value at the fixed point.
> - $T$ — the length of the input sequence, when the layer acts on a sequence $x_{1:T}$.

```quote
We present a new approach to modeling sequential data: the deep equilibrium model (DEQ). Motivated by an observation that the hidden layers of many existing deep sequence models converge towards some fixed point, we propose the DEQ approach that directly finds these equilibrium points via root-finding. Such a method is equivalent to running an infinite depth (weight-tied) feedforward network, but has the notable advantage that we can analytically backpropagate through the equilibrium point using implicit differentiation.
```

## Remarks

- The source writes the hidden state in bold as `\mathbf{z}`, the layer as $f^{[i]}_\theta$ when it is layer-dependent, and the input sequence as `\mathbf{x}_{1:T}`; this note writes $z$, $f_\theta$ and $x_{1:T}$.
- The definition does not require that the iteration converge. The source says that to find the equilibrium reliably the layer "needs to be stable and constrained" (Section 3.2), and that its instantiations are examples of stable transformations; that further condition is the note [[Stable equilibrium layer]].
