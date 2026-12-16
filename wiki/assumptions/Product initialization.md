---
type: assumption
summary: "The initial weight vector is drawn from a product distribution, with each coordinate sampled independently."
axis: initialization
source: "[[yehudai2020learning]]"
locator: "Theorem 3.1"
models: ["[[Learning a single neuron]]"]
review: draft
---

The initial weight vector $w_0$ has independent coordinates: each coordinate $w_{0,j}$ is drawn independently from a one-dimensional distribution, and the distributions may differ across coordinates. The initial vector is drawn independently of the data.

```quote
Suppose that $\sigma$ is the ReLU function (with the convention that $\sigma^{\prime}(z)=\mathbbm{1}(z>0)$), and assume that $\mathbf{w}$ is sampled from a product distribution $D_{\mathbf{w}}$ (namely, each $w_{i}$ is sampled independently from some distribution ${D}_{\mathbf{w}}^{i}$).
```

## Remarks

- The source writes the initial vector as `\mathbf{w}` and its product law as `D_{\mathbf{w}}`; this note writes $w_0$ and states independence coordinate by coordinate.
- The source notes that the condition covers standard initializations used in practice, such as Xavier initialization (Section 3.1). The ReLU part of the quoted passage is the activation condition, recorded separately as [[Rectified linear activation of a single neuron]].
