---
type: assumption
summary: The statement holds for a layer trained by gradient descent, with the first layer fixed and arbitrary below it and the layers above it at their i.i.d. initialization.
axis: algorithm
source: "[[radhakrishnan2022mechanism]]"
locator: "Theorem 1"
review: draft
---

The source's layer-wise training scheme applies its theorem to one trainable layer at a time: the statement holds for a layer whose weights are trained by gradient descent, with the first layer's weight matrix $W^{(1)}$ fixed at an arbitrary value and the layers above the trainable one at their i.i.d. initialization and fixed. The source applies the theorem recursively: it shows the statement for the first layer, then fixes that layer and applies the theorem to the second layer and proceeds inductively; at each step the layers above the current one stay at their i.i.d. initialization.

```quote
Suppose $W_{1}$ is fixed and arbitrary. Let $\{(x_{i},y_{i})\}_{i=1}^{n}\subset\mathbb{R}^{d}\times\mathbb{R}$. If $x\sim\mathcal{N}(0,I_{d})$, then [...] Theorem 1 can be directly applied in a recursive fashion to prove the ansatz holds for any layer of a deep network. In particular, we simply consider the layer-wise training scheme in which we show the ansatz holds for the first layer, and then fix the first layer and apply Theorem 1 to the second layer and proceed inductively.
```

## Remarks

- The condition is about how the network is trained, not about the values of the fixed weights: $W^{(1)}$ may be any matrix, initialized or trained earlier and then held.
- The scheme is what lets the statement hold for a layer above the first: the theorem's conclusion for layer $\ell$ is applied after layer $\ell-1$ has been shown to satisfy it and then fixed, while the layers above layer $\ell$ remain at their i.i.d. initialization, never trained.
- The source's Table 1 lists this together with the gradient independence ansatz as the settings of its Theorem 1; see [[The neural feature ansatz holds for a deep ReLU network with a fixed first layer and infinite later widths]].