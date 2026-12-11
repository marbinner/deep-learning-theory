---
type: assumption
summary: The widths of the hidden layers are fixed multiples of one width, and that width tends to infinity while the depth and the ratios stay fixed.
axis: regime
source: "[[karakida2019universal]]"
locator: "Section 2.2"
review: draft
---

The widths of the hidden layers are fixed multiples of one width $m$, and $m$ tends to infinity while the depth of the network and the ratios of the widths of consecutive layers stay fixed. The source writes the width as $M$ and the ratio of layer $l$ as $\alpha_l$, and takes the limit of large $M$ with the coefficients $\alpha_l$ constant.

> [!notation]
> - $M$ — the width of a hidden layer, in the source's notation.
> - $\alpha_l$ — the ratio of the width of layer $l$ to the width $M$, in the source's notation.

```quote
Regarding the network width, we set $M_{l}=\alpha_{l}M\ \ (l\leq L-1)$ and consider the limiting case of large $M$ with constant coefficients $\alpha_{l}$.
```

## Remarks

- The condition is on the widths alone; it says nothing about the number of training examples, the input dimension or the depth, which stay fixed or grow as the statement that uses it says.
- The other source, [[amari2018fisher]], applies a width-growing mean-field limit to a residual network (Section 6). This paper only says that its framework could be extended to other architectures such as residual networks by using the corresponding mean-field theory (Section 5).
