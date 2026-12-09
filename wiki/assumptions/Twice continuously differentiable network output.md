---
type: assumption
summary: For every input, the output of the network is twice continuously differentiable in the parameters away from the origin.
axis: architecture
source: "[[lyu2020gradient]]"
locator: "Section 4.1, Assumption (S1)"
uses: ["[[Homogeneous network]]"]
review: draft
---

For every fixed input $x$, the output $\Phi(\,\cdot\,; x)$ of the network is twice continuously differentiable as a function of the parameters, everywhere but at the origin.

```quote
(S1). (Smoothness). For any fixed ${\bm{x}}$, $\Phi(\,\cdot\,;{\bm{x}})$ is $\mathcal{C}^{2}$-smooth on $\mathbb{R}^{d}\setminus\{{\bm{0}}\}$. [...] While (S1) does not hold for neural networks with ReLU, it does hold for neural networks with smooth homogeneous activation such as the quadratic activation $\phi(x):=x^{2}$
```

## Remarks

The condition does not hold for networks with ReLU activations. It holds for homogeneous activations that are smooth, such as the square, and the source also names powers of the ReLU above two.
