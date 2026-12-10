---
type: assumption
summary: In computing gradients of the network, every weight matrix may be replaced by an independent identically distributed copy without changing the gradient.
axis: architecture
source: "[[radhakrishnan2022mechanism]]"
locator: "Gradient Independence Ansatz"
review: draft
---

In computing the gradient of the network's output with respect to its input, every multiplication by a weight matrix $W_\ell$ may be replaced by a multiplication by an independent identically distributed copy of $W_\ell$, without changing the gradient. The source calls this the gradient independence ansatz (GIA) and notes that it is implicit in the original neural tangent kernel derivation and has been used across analyses of neural networks.

```quote
Gradient Independence Ansatz (GIA). [...] In computing gradients, whenever we multiply by a weight matrix, $W_{\ell}$, we can instead multiply by an i.i.d. copy of $W_{\ell}$ without changing the gradient. [...] This condition is required for establishing the closed form of the deep NTK presented in [36] as observed in [92] but is not needed to establish transition to linearity (e.g., [48]). In [3], the authors rigorously prove the gradient independence ansatz for fully connected neural networks with ReLU activation functions.
```

## Remarks

- The condition is an ansatz, not a theorem of the source: it simplifies the correlation structure of the weights in the gradient. The source notes that it has been proved rigorously for fully connected ReLU networks elsewhere (reference [3] of the source).
- It is needed for the closed form of the deep neural tangent kernel and for [[The neural feature ansatz holds for a deep ReLU network with a fixed first layer and infinite later widths]]; the source's Table 1 marks which of its results need it.
- The condition restricts the architecture through the statistics of the weights in the gradient, which is why its `axis` is architecture and not algorithm.