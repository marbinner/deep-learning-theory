---
type: definition
kind: object
summary: A network with one hidden layer whose units are linear, so that its output is a linear map that is a product of the output weight vector and the hidden weight matrix.
axis: architecture
source: "[[li2022analyzing]]"
locator: "Section 4.1"
models: ["[[Two-layer network]]"]
review: draft
---

A **two-layer linear network** of width $m$ gives an input $x \in \mathbb{R}^{d}$ the output

$$f(x;\theta)=\frac{1}{\sqrt{m}}\sum_{q=1}^{m}a_q\,w_q^\top x=\frac{1}{\sqrt{m}}\,a^\top W x,$$

where $w_q \in \mathbb{R}^{d}$ is the weight vector of hidden unit $q$, $a_q \in \mathbb{R}$ is the output weight of unit $q$, $W \in \mathbb{R}^{m \times d}$ stacks the hidden weights by rows, and $a \in \mathbb{R}^{m}$ stacks the output weights. There is no bias term.

```quote
Model: In this section, we study a two-layer neural network with linear activation, i.e. $f(x)=\sum_{q=1}^{m}\frac{1}{\sqrt{m}}a_{q}\bm{w}_{q}x=\frac{1}{\sqrt{m}}\bm{A}^{\top}\bm{W}x$ where $\bm{W}=[\bm{w}_{1},...,\bm{w}_{m}]^{\top}\in\mathbb{R}^{m\times d}$, $\bm{A}=[a_{1},...,a_{m}]\in\mathbb{R}^{m}$.
```

> [!notation]
> - $a$ — the output layer weight vector, in $\mathbb{R}^{m}$.
> - $q$ — the index of a hidden unit, from $1$ to $m$.

## Remarks

- The network computes a linear map of $x$, so it is the [[Deep linear network (definition)|deep linear network]] of depth two, and its training loss is not convex in the parameters. The model system [[Two-layer network]] covers networks of this shape with any activation; this note fixes the linear activation and the scaling $1/\sqrt{m}$.
- The source writes the output weight vector as `A` and the hidden weight matrix as `W`; the wiki reserves `W` for the weight matrix of a layer, so this note writes the output weight vector `a`, and keeps the hidden weight matrix `W`. The source writes the input as `x`, the hidden weights as `w_q` and the output weights as `a_q`.
- [[li2022analyzing]] trains this network with the [[Squared loss|squared loss]] from a symmetric initialization that makes the first output zero: the output weights come in pairs $\pm a_q$ and the hidden weights pair the same way, with $\sum_{q=1}^{m/2} w_q w_q^\top = \frac{m}{2d} I_d$. A result that needs the initialization names it.
