---
type: assumption
summary: Each residual block applies the activation and one square weight matrix, divided by the depth and the square root of the width, and the output is an average over the last layer times an output scale.
axis: architecture
source: "[[narovlansky2026early]]"
locator: "Section 1, Eqs. (1.1)-(1.3)"
review: draft
---

The network has $L$ residual blocks of width $m$ and computes, from an input $x\in\mathbb{R}^d$,

$$z^{(0)}=\frac{1}{\sqrt d}\,W^{(0)}x,\qquad z^{(l)}=z^{(l-1)}+\frac{1}{L\sqrt m}\,W^{(l)}\varphi\bigl(z^{(l-1)}\bigr),\qquad f(x)=\frac{\gamma}{m}\,W^{(L+1)}\varphi\bigl(z^{(L)}\bigr),$$

for $l=1,\dots,L$. The first layer has the matrix $W^{(0)}\in\mathbb{R}^{m\times d}$, block $l$ has $W^{(l)}\in\mathbb{R}^{m\times m}$, and the output layer has the row vector $W^{(L+1)}\in\mathbb{R}^{1\times m}$. All of them are trained. The output scale $\gamma$ is one unless a statement says otherwise.

> [!notation]
> - $z^{(l)}$ — the hidden state after block $l$, a vector with $m$ entries.
> - $\gamma$ — the output scale, a number that may depend on the input dimension.

```quote
where the final $1/N$ normalization and the $1/L$ factors after each $W^{(l)}$ gives the so-called mean-field parameterization
```

## Remarks

- The source calls these blocks of zero hidden layers. It writes the width as `N`, the input dimension as `N_0` and the activation as `φ`.
- The width of the blocks equals the dimension of the hidden state. In [[Two-layer residual blocks divided by the depth times the block width]] the two sizes are separate and each block has two trained matrices. The factor $1/L$ is common to both.
- The source repeats its experiments with blocks that have one hidden layer and reports essentially the same behaviour (Section 7).
