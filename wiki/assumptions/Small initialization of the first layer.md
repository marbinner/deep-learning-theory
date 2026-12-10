---
type: assumption
summary: The first half of the first-layer weights are drawn uniformly on a sphere of radius polynomially small in the width, sample size and dimension, shrinking with first-stage steps, and the second half mirrors them.
axis: initialization
source: "[[zhang2026neural]]"
locator: "Assumption 7, Section 3"
review: draft
---

The first-layer weights of the [[Two-layer network (definition)|two-layer network]] are set from $w_1, \dots, w_{m/2}$, which are drawn independently and uniformly on the sphere of radius $\varepsilon$ in $\mathbb{R}^d$, with $w_j = w_{m-j}$ for $j \le m/2$, where

$$\varepsilon \le \frac{1}{c_\varepsilon\, m\, n^{1/2}\, d^{7/2}} \left(\frac{4}{5}\right)^{T_1},$$

where $c_\varepsilon$ is a universal constant, $m$ is the width, $n$ the sample size and $T_1$ the number of first-stage steps of the training.

```quote
For the first half of the features ${\bm{w}}_{j}$, we initialize them independently and uniformly on the sphere of radius $\epsilon_{0}$. [...] We set the initialization level $\epsilon_{0}\leq\frac{1}{C_{\epsilon}mn^{1/2}d^{7/2}}\left(\frac{4}{5}\right)^{\mathrm{T}_{1}}$, where $C_{\epsilon}$ is a universal constant.
```

> [!notation]
> - $\varepsilon$ — the radius of the sphere on which the first-layer weights are initialized.
> - $c$ — a universal constant in the bound on the initialization radius.
> - $T_1$ — the number of steps of the first stage, on the first layer.

## Remarks

- The source writes the radius as `ε_0` and the constant as `C_ε`; this note writes the radius $\varepsilon$ and the constant $c_\varepsilon$.
- The source notes that the radius needs only be polynomially small when $T_1 = o(\log d)$, which is the range of first-stage times its theorem allows.
- The output weights are initialized separately, as Rademacher variables with $a_j = -a_{m-j}$, which is part of [[Layer-wise gradient descent]] and not of this condition.
