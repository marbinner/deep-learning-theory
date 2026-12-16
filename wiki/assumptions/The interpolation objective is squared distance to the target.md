---
type: assumption
summary: The loss is the squared Euclidean distance between the output-space point and a fixed target.
axis: objective
source: "[[lucas2021analyzing]]"
locator: "Theorem 3 and Appendix A"
review: draft
---

The objective on output space is

$$\mathcal{L}(z) = \lVert z - z^\star \rVert_2^2$$

for a fixed target $z^\star \in \mathbb{R}^{c}$ and curves $z$ in $\mathbb{R}^{c}$.

```quote
Let $\mathcal{L}(\mathbf{z})=\|\mathbf{z}-\mathbf{z}^{*}\|_{2}^{2}$ for $\mathbf{z}^{*}\in\mathbb{R}^{d}$, and let $\mathbf{z}:(0,1)\rightarrow\mathbb{R}^{d}$ be a smooth curve in $\mathbb{R}^{d}$ with $\mathbf{z}(1)=\mathbf{z}^{*}$ and $\mathcal{L}(\mathbf{z}(0))>0$.
```

> [!notation]
> - $z$ — a point of output space; the source writes it `\mathbf{z}`.
> - $z^\star$ — the target point; the source writes it `\mathbf{z}^{*}`.
> - $c$ — the dimension of the output space; the source writes `d`.

## Remarks

- This is the squared-error objective used in the source's Theorem 3 ([[lucas2021analyzing]]).
