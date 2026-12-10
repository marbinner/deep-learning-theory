---
type: definition
kind: object
summary: The derivative of the network's output with respect to its input, a product of one Jacobian factor per layer, the matrix that back-propagation transports errors through the network.
axis: architecture
source: "[[pennington2017resurrecting]]"
locator: "Section 2.1, Eq. (2)"
models: []
review: draft
---

The **input-output Jacobian** of a fully connected network with activation $\varphi$ is the derivative of its output with respect to its input,

$$J = \frac{\partial f(x; \theta)}{\partial x} = \prod_{l=L}^{1} \operatorname{diag}\bigl(\varphi'(z^{(l)})\bigr) W^{(l)},$$

where $z^{(l)}$ are the pre-activations of layer $l$ and the product is taken in the order the layers are applied, so that the factor of the first layer stands rightmost. Each factor is the weight matrix of a layer times the diagonal matrix of the activation's derivative at that layer's pre-activations; for a linear layer the diagonal factor is the identity. The gradient of the loss with respect to the parameters is built from the same factors, one for each layer between the parameter and the output.

> [!notation]
> - $J$ — the input-output Jacobian, the derivative of the network's output with respect to its input.
> - $z^{(l)}$ — the pre-activations of layer $l$, the input of the activation $\varphi$ of that layer.

```quote
Now consider the input-output Jacobian given by

$$\begin{split}\mathbf{J}=\frac{\partial\mathbf{x}^{L}}{\partial\mathbf{h}^{0}}=\prod_{l=1}^{L}\mathbf{D}^{l}\mathbf{W}^{l}.\end{split}$$

(2)

Here [...] is a diagonal matrix with entries [...]. The input-output Jacobian [...] is closely related to the backpropagation operator mapping output errors to weight matrices at a given layer; if the former is well conditioned, then the latter tends to be well-conditioned for all weight layers.
```

## Remarks

- The source writes the network with square `NxN` weight matrices, an input `h^0` and the activation `phi`; this note writes the fully connected network of the [[Notation for data and models]] registry, whose layer $l$ has weight matrix $W^{(l)}$ in $\mathbb{R}^{m_l \times m_{l-1}}$ and activation $\varphi$, and drops the biases, which do not enter the derivative with respect to the input. The source's product runs from the first layer to the last; this note writes the same product from the last layer to the first, so that the factors read in the order they act.
- The definition is stated for a fully connected network. In a [[Recurrent network (definition)|recurrent network]] the same object is a product of one Jacobian per time step over the steps between the two states, and its entries are indexed by steps rather than by layers.
- The gradient with respect to the parameters of layer $l$ is the outer product of the error transported to layer $l$ with the post-activation of layer $l-1$; the transported error carries the factors of the layers above $l$. The source says the conditioning of $J$ and of the back-propagation operator "tend[ ] to" be linked, and this note does not claim more: the vanishing and exploding gradient results of this wiki are stated for the product structure, not for the conditioning of $J$ alone.
