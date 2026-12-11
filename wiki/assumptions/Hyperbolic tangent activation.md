---
type: assumption
summary: Every layer of the network applies the hyperbolic tangent elementwise to its pre-activation.
axis: architecture
source: "[[liu2020neural]]"
locator: "Section 2.2 and Theorem 2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Every layer of the network applies the activation $\varphi(x) = \tanh(x)$ elementwise to its pre-activation. The depth and the widths are arbitrary and fixed.

```quote
Next, we prove a similar theorem for $\tanh$ activation. Naturally, a $\tanh$ network extrapolates like a constant function. [...] Consider a feed forward network $f_{\mathrm{tanh}}(x)$, with arbitrarily fixed depth $h$ and widths $d_{1},...,d_{h+1}$.
```

## Remarks

- The source writes the activation as `\sigma` in its definition of a feedforward network and as `f_{\mathrm{tanh}}` for the network; this wiki writes the activation as $\varphi$ and reserves $\sigma$ for a standard deviation.
- The source proves the corresponding statement for a ReLU network as Theorem 1, and argues that any continuous activation that tends asymptotically to ReLU or to tanh obeys the same conclusion (Section 2.2).
