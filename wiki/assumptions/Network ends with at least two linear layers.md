---
type: assumption
summary: The network consists of nonlinear layers followed by at least two linear layers, the last of which outputs one score per class.
axis: architecture
source: "[[jacot2024wide]]"
locator: "Section 1 and Section 3"
review: draft
---

The network is a composition of nonlinear layers, with one pointwise activation, followed by at least two linear layers. Its final layer maps to as many entries as there are classes.

```quote
In this paper, we provide the first end-to-end proof of within-class variability collapse (NC1) for a class of networks that end with at least two linear layers. [...] We consider a neural network with $L_{1}$ non-linear layers with activation function $\sigma:\mathbb{R}\to\mathbb{R}$ followed by $L_{2}$ linear layers.
```

## Remarks

- The source writes the activation as `σ`; this wiki writes it $\varphi$.
- The linear layers form the linear head whose balancedness and conditioning are the subject of the sufficient conditions of [[jacot2024wide]].
