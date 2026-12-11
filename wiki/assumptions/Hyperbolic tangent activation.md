---
type: assumption
summary: Every hidden layer of the network applies the hyperbolic tangent elementwise to its pre-activation, and the last layer is linear, with no activation and no bias.
axis: architecture
source: "[[liu2020neural]]"
locator: "Definition 1 and Theorem 2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Every hidden layer of the network applies the [[Hyperbolic tangent|hyperbolic tangent]] activation $\varphi(x) = \tanh(x)$ elementwise to its pre-activation, and the last layer is linear, with no activation and no bias. The depth and the widths are arbitrary and fixed.

```quote
Let $f_{\sigma}(x)=W_{h}\sigma...\sigma W_{1}x$ be a function from $\mathbb{R}^{d_{1}}\to\mathbb{R}^{d_{h+1}}$, where $\sigma$ is the activation function applied element-wise to its input vector [...] Consider a feed forward network $f_{\mathrm{tanh}}(x)$, with arbitrarily fixed depth $h$ and widths $d_{1},...,d_{h+1}$.
```

## Remarks

- The source writes the activation as `\sigma` in its definition of a feedforward network and as `f_{\mathrm{tanh}}` for the network; this wiki writes the activation as $\varphi$ and reserves $\sigma$ for a standard deviation.
- The source proves the corresponding statement for a ReLU network as Theorem 1, and argues that any continuous activation that tends asymptotically to ReLU or to tanh obeys the same conclusion (Section 2.2).
