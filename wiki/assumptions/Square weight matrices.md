---
type: assumption
summary: Every layer of the network has a square weight matrix, so the width is the input and the output dimension of each layer.
axis: architecture
source: "[[adler2024complexity]]"
locator: "Section 2.2"
review: draft
---

Every layer of the network applies an affine map whose weight matrix is square, of the width by the width, so each layer takes a vector of the width and returns one. The bias of each layer is a vector of the width. The condition is what lets a count of parameters become a count of neurons: a network of depth $L$ and width $m$ then has $O(L m^2)$ parameters.

```quote
For our upper bounds, we restrict to parameter driven algorithms computed by a multi-layer perceptron (MLP) of depth $d$ and fixed width $n$. Let $\mathbf{x}\in\{0,1\}^{n}$ be the input. Each layer $L_{i}$ applies an affine map followed by a Rectified Linear Unit (ReLU):

$$L_{i}(\mathbf{z})\;=\;\mathrm{ReLU}\bigl(A_{i}\mathbf{z}+\mathbf{b}_{i}\bigr),$$

where $A_{i}\in\mathbb{R}^{n\times n}$ and $\mathbf{b}_{i}\in\mathbb{R}^{n}$ are the parameters of layer $i$.
```

## Remarks

The paper states it for the upper-bound model, and uses it for the step from the length of the parameter description to the number of neurons, which it gives as $\Omega(\sqrt{m'\log m'})$ for square matrices and a constant number of bits per parameter. Its bound on the description itself holds for any parameter-driven algorithm and does not need this condition.
