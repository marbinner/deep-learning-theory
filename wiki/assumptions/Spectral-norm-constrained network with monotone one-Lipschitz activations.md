---
type: assumption
summary: "Every weight matrix of the network has spectral norm at most one and every activation is applied entrywise, is monotone, and is 1-Lipschitz."
axis: architecture
source: "[[anil2019sorting]]"
locator: "Theorem 1"
implies: ["[[One-Lipschitz activation]]"]
review: draft
---

The network is a feedforward network $f:\mathbb{R}^d\to\mathbb{R}$ whose weight matrices satisfy

$$\lVert W^{(l)} \rVert \le 1 \qquad \text{for every layer } l,$$

where $\lVert W^{(l)} \rVert$ is the spectral norm of layer $l$'s weight matrix, and whose activation functions are applied entrywise, are monotone, and are 1-Lipschitz. The source states the condition for a scalar-valued network; it does not require the activations to be the same function in every layer.

```quote
Consider a neural net, $f:\mathbb{R}^{n}\rightarrow\mathbb{R}$, built with matrix 2-norm constrained weights ($||\mathbf{W}||_{2}\leq 1$) and 1-Lipschitz, element-wise, monotonic activation functions.
```

## Remarks

- The source writes the input dimension as $n$ and the weight matrices in bold; this note writes the input dimension $d$ and the spectral norm $\lVert W^{(l)} \rVert$.
- The condition implies [[One-Lipschitz activation]], and adds to it the spectral norm bound on the weights and the monotonicity of the activations.
- It restricts the architecture only; the theorem that uses it adds the condition that the gradient of the network has Euclidean norm one almost everywhere, which is a property of the function computed rather than a condition on the data or the training procedure.
