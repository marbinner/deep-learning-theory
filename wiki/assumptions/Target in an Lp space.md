---
type: assumption
summary: The target belongs to Lq of the input space for some finite exponent q, so its q-th power is integrable.
axis: target
source: "[[park2020minimum]]"
locator: "Section 2"
review: draft
---

The target $f^\star$ belongs to $L^q(\mathbb{R}^d, \mathbb{R}^c)$ for some $q \in [1, \infty)$: it is measurable and

$$\int_{\mathbb{R}^d} \lVert f^\star(x) \rVert^q \, \mathrm{d}x < \infty ,$$

and the approximation is measured in the $L^q$ norm, $\lVert f - f^\star \rVert_q = \left( \int_{\mathbb{R}^d} \lVert f(x) - f^\star(x) \rVert^q \, \mathrm{d}x \right)^{1/q}$. The class includes every continuous function of compact support, and it is not restricted to a compact domain.

> [!notation]
> - $q$ — the exponent of the $L^q$ space, a real number in $[1, \infty)$.
> - $c$ — the output dimension, the number of entries of a label $y$.

```quote
For $p\in[1,\infty)$, we also define $L^{p}(\mathcal{X},\mathcal{Y})$ to be the class of $L^{p}$ functions from $\mathcal{X}$ to $\mathcal{Y}$, endowed with the $L^{p}$-norm: $\left\|{f}\right\|_{p}:=(\int_{\mathcal{X}}\left\|{f(x)}\right\|_{p}^{p}dx)^{1/p}$.
```

## Remarks

- The source writes the exponent as `p` and the norm as `\|\cdot\|_p`; this wiki writes $q$ because $p$ is the number of trainable parameters, and $\lVert \cdot \rVert_q$ for the norm.
- A continuous target on a compact set is in $L^q$ for every finite $q$, so [[Continuous target on a compact set]] is a stronger condition on this part when the domain is compact; the two are stated separately because $L^q$ targets need not be continuous and the domain need not be compact.
- The exponent $q$ is fixed by the statement; a statement that holds for every finite $q$ says so.
