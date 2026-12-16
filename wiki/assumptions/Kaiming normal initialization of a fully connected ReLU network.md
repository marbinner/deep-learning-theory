---
type: assumption
summary: "A fully connected ReLU network has zero biases and independent Gaussian weights of variance twice the inverse fan-in, the Kaiming normal initialization."
axis: initialization
source: "[[iyer2023maximal]]"
locator: "Section 3.2 and Section 5.1"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A fully connected ReLU network has zero biases, and the weights of each layer are independent Gaussian variables with mean zero and variance twice the inverse of that layer's fan-in, $W^{(l)}_{ij}\sim\mathcal{N}(0,2/m_{l-1})$. The source calls this the Kaiming normal initialization scheme.

```quote
We primarily focus on constant width, fully-connected deep ReLU networks trained with SGD, that are initialized with the Kaiming normal initialization scheme. [...] Note that we have set the biases in the network to $0$. Moreover, we will assume that the weights are independent Gaussians $W_{ij}^{(\ell)}\sim\mathcal{N}\left(0,2/n_{\ell-1}\right)$.
```

## Remarks

- The source writes the widths of the layers as $n_l$ and the fan-in of layer $l$ as $n_{l-1}$; here they are $m_l$ and $m_{l-1}$.
- The empirical part of the source describes the same scheme as Kaiming normal initialization with batch size 128 (Section 3.2); the zero-bias and variance conventions are stated in Section 5.1 for the Hessian theorem.
