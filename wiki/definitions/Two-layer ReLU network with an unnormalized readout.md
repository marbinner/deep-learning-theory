---
type: definition
kind: object
summary: A two-layer network whose output is the sum of its ReLU units, with no factor in front of the sum and no biases.
axis: architecture
source: "[[shan2021theory]]"
locator: "Section 6.1, Eq. (13)"
models: ["[[Two-layer network]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

A **two-layer ReLU network with an unnormalized readout** of width $m$ gives an input $x \in \mathbb{R}^d$ the output

$$f(x; \theta) = \sum_{j=1}^{m} V_j\, \varphi(w_j^\top x),$$

where $w_j \in \mathbb{R}^d$ are the first-layer weights, $V_j \in \mathbb{R}$ is the second-layer weight of unit $j$, and $\varphi$ is the ReLU activation, the positive part of its argument. There is no bias and no factor in front of the sum.

> [!notation]
> - $V_j$ — the second-layer weight of unit $j$.

```quote
Then the output of two-layer ReLU network with a scalar output can be written as

$$f\left(\bm{x^{\mu}}\right)=\sum_{i=1}^{M}V_{i}\phi_{i}^{\mu},$$

(13)

where $\phi_{i}^{\mu}=\text{ReLU}(\bm{w}_{i}\cdot\bm{x}^{\mu})$.
```

## Remarks

- The source writes `M` for the width and `V_i` for the second-layer weight; this note writes $m$ and $V_j$.
- The difference from [[Two-layer ReLU network (definition)]] is the factor $1/\sqrt{m}$ in front of the sum there, and the input convention: that definition takes the inputs in $\mathbb{R}^{d+1}$, where a constant coordinate of the input can act as a bias, and says of its formula that it "has no separate bias term". This network takes the inputs in $\mathbb{R}^d$ and has no bias either, as the source's experiment states ("The network did not have biases"). The class of functions is the same up to the scale of the output, but the tangent kernel and the relative rates of its blocks depend on the convention. A result says which convention it uses.
- The network is the [[Bias-free fully connected ReLU network|bias-free fully connected ReLU network]] of two layers with one output.
