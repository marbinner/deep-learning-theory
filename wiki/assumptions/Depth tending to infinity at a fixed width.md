---
type: assumption
summary: The number of layers grows without bound while the width of every layer and every other scale of the network stay fixed.
axis: regime
source: "[[daneshmand2020batch]]"
locator: "Section 3.2, Lemma 3"
review: draft
---

The depth $L$ of the network tends to infinity, while the width of its layers and the scale of any residual branch stay fixed. It is the opposite limit to [[Width tending to infinity at a fixed depth]].

```quote
Interestingly, even residual skip connections cannot avoid rank collapse for very deep neural networks, unless one is willing to incorporate a depth dependent down-scaling of the parametric branch
```

## Remarks

In this limit the theory of products of independent random matrices, with its Lyapunov exponents, describes a linear network at initialization. The joint limit, where depth and width grow together, is [[Joint scaling limit of the number of factors and the widths]].
