---
type: definition
kind: object
summary: A network with one hidden layer of ReLU units, whose output is the weighted sum of the units divided by the square root of the width.
axis: architecture
source: "[[basri2019convergence]]"
locator: "Section 3.1, Eq. (1)"
models: ["[[Two-layer network]]"]
review: draft
---

A **two-layer ReLU network** of width $m$ gives an input $x \in \mathbb{R}^{d+1}$ the output

$$f(x;\theta)=\frac{1}{\sqrt{m}}\sum_{j=1}^{m}a_j\,\varphi(w_j^\top x),$$

where the $w_j \in \mathbb{R}^{d+1}$ are the first-layer weights, the $a_j \in \mathbb{R}$ are the second-layer weights, and $\varphi$ is the ReLU activation, the positive part of its argument. The formula has no separate bias term.

> [!notation]
> - $a_j$ — the second-layer weight of unit $j$.

```quote
We consider a network with two layers, implementing the function

$$f(\mathbf{x};W,\mathbf{a})=\frac{1}{\sqrt{m}}\sum_{r=1}^{m}a_{r}\sigma(\mathbf{w}_{r}^{T}\mathbf{x}),$$

[...] and $\sigma$ denotes the ReLU function, $\sigma(x)=\max(x,0)$. This model does not explicitly include bias.
```

## Remarks

- The input has $d + 1$ coordinates because the sources take the inputs on the sphere of dimension $d$.
- The definition fixes the class of functions. Which of the two layers is trained, and from which initialization, a result says separately.
- [[cao2021understanding]] write the same class with another scaling of the two layers, `\sqrt{m}\cdot\mathbf{W}_{2}\sigma(\mathbf{W}_{1}\mathbf{x})`. Where the scaling matters, a result says which it uses.
- A unit gets a bias without a change to the formula, as the weight of a constant coordinate that is appended to the input: [[Bias through a constant input coordinate]]. A result for the network with a bias names that condition. Without one the network cannot represent every function on the sphere: [[A bias-free two-layer ReLU network cannot represent odd frequencies above one]].
