---
type: assumption
summary: Every entry of every weight matrix and of the output layer is drawn independently from a standard normal distribution.
axis: initialization
source: "[[du2019gradient]]"
locator: "Section 3.3"
review: draft
---

At the start of training, every entry of every weight matrix $W^{(l)}$ and every entry of the output layer $a$ of a [[Fully connected network with a width-normalized activation|width-normalized network]] or of a [[Residual network with depth-scaled branches|depth-scaled residual network]] is drawn independently from the standard normal distribution $\mathcal{N}(0, 1)$. The widths are fixed and the draws are independent across layers.

```quote
For every level $h\in[H]$, each entry is sampled from a standard Gaussian distribution, $\mathbf{W}_{ij}^{(h)}\sim N(0,1)$ and each entry of the output layer $\mathbf{a}$ is also sampled from $N(0,1)$.
```

## Remarks

- The network's normalization by $1/\sqrt{m}$ sits outside the activation, so the standard normal weights are the whole initialization: the source does not scale the variance of a weight by the width, as the [[Gaussian initialization of a fully connected network]] does.
- The source writes `\mathbf{W}^{(h)}` and `\mathbf{a}`; here they are $W^{(l)}$ and $a$, with the layer index of this wiki.
