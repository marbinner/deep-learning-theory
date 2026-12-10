---
type: definition
kind: object
summary: "A two-layer network of ReLU units with a bias in each unit, whose output is the weighted sum of the units with no factor in front of the sum."
axis: architecture
models: ["[[Two-layer network]]"]
source: "[[barak2022hidden]]"
locator: "Appendix A.2"
review: draft
---

A **two-layer ReLU network with a bias and an unnormalized readout** of width $m$ gives an input $x \in \mathbb{R}^d$ the output

$$f(x;\theta)=\sum_{j=1}^{m}V_j\,\varphi\bigl(w_j^\top x+b_j\bigr),$$

where $w_j \in \mathbb{R}^d$ is the first-layer weight of unit $j$, $b_j \in \mathbb{R}$ is its bias, $V_j \in \mathbb{R}$ is its second-layer weight, and $\varphi$ is the ReLU activation, the positive part of its argument. There is no factor in front of the sum.

```quote
In this setting, a 2-layer MLP with width $h$ and activation function $\sigma:\mathbb{R}\rightarrow\mathbb{R}$, parameterized by $W\in\mathbb{R}^{r\times n},b\in\mathbb{R}^{r},u\in\mathbb{R}^{r}$, specifies the function [...] where $\sigma(\cdot)$ is applied entrywise.
```

> [!notation]
> - $V_j$ — the second-layer weight of unit $j$; $V_j$ is the weight of the output layer.

## Remarks

- The source writes the width as `h` in one sentence and as `r` in the shape of `W`, and writes the output weights as `u`; this note writes $m$ for the width and $V_j$ for the output weight, as the wiki's notation for a two-layer network does.
- The difference from [[Two-layer ReLU network with an unnormalized readout]] is the bias, which every unit here has and which the source shows is necessary to break the symmetry of the majority function when the parity degree is odd (Appendix C.2). The difference from [[Two-layer ReLU network (definition)]] is the factor in front of the sum and the bias.
- A result that holds for this network must say so; the factor in front of the sum changes the scale of the output and the relative rates of the layers.