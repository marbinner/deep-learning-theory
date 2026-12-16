---
type: assumption
axis: [architecture, initialization]
architectures: ["[[Multilayer perceptron]]"]
summary: "A single fully connected layer applies the ReLU activation to the output of a Gaussian weight matrix and bias whose entries have variance one over the output width."
source: "[[liang2022mind]]"
locator: "Theorem 1"
review: draft
---

A single feedforward layer maps an input $x \in \mathbb{R}^d$ to $\varphi(Wx+b)$, where $W \in \mathbb{R}^{m \times d}$ has independent entries drawn from $\mathcal{N}(0, 1/m)$, $b \in \mathbb{R}^{m}$ has independent entries drawn from $\mathcal{N}(0, 1/m)$, and $\varphi$ is the [[ReLU]] activation applied elementwise. Here $m$ is the number of output units and $d$ the input dimension.

```quote
Suppose $u,v\in\mathbb{R}^{d_{\mathrm{in}}}$ are any two fixed vectors such that $\mathinner{\!\left\lVert u\right\rVert}=r\mathinner{\!\left\lVert v\right\rVert}$ for some $r>0$, $\mathbf{W}\in\mathbb{R}^{d_{\mathrm{out}}\times d_{\mathrm{in}}}$ is a random weight matrix where each element $\mathbf{W}_{k,l}\sim\mathcal{N}(0,d_{\mathrm{out}}^{-1})$ for $k\in[d_{\mathrm{out}}]$, $l\in[d_{\mathrm{in}}]$, and $\mathbf{b}\in\mathbb{R}^{d_{\mathrm{out}}}$ is a random bias vector such that $\mathbf{b}_{k}\sim\mathcal{N}(0,d_{\mathrm{out}}^{-1})$ for $k\in[d_{\mathrm{out}}]$.
```

> [!notation]

## Remarks

- The source writes the output width as `d_{\mathrm{out}}` and the input width as `d_{\mathrm{in}}`; this note writes $m$ and $d$, the wiki's symbols for the width and the input dimension.
- The assumption fixes both the single-layer architecture and the random Gaussian weights and biases; it is the setting of Theorem 1 of the source, in which the layer is applied once to two fixed vectors.
