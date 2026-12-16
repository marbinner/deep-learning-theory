---
type: assumption
summary: The output-space curve is smooth and ends at the target, with positive loss at its start.
axis: trajectory
source: "[[lucas2021analyzing]]"
locator: "Theorem 3 and Appendix A"
review: draft
---

Let $z : (0,1) \to \mathbb{R}^{c}$ be a smooth curve in output space with $z(1) = z^\star$ for the target $z^\star \in \mathbb{R}^{c}$, and with $\mathcal{L}(z(0)) > 0$.

```quote
Let $\mathcal{L}(\mathbf{z})=\|\mathbf{z}-\mathbf{z}^{*}\|_{2}^{2}$ for $\mathbf{z}^{*}\in\mathbb{R}^{d}$, and let $\mathbf{z}:(0,1)\rightarrow\mathbb{R}^{d}$ be a smooth curve in $\mathbb{R}^{d}$ with $\mathbf{z}(1)=\mathbf{z}^{*}$ and $\mathcal{L}(\mathbf{z}(0))>0$.
```

> [!notation]
> - $z$ — the curve in output space; the source writes it `\mathbf{z}`.
> - $z^\star$ — the target point of output space; the source writes it `\mathbf{z}^{*}`.
> - $c$ — the dimension of the output space; the source writes `d`.

## Remarks

- This is the curve condition of the source's Theorem 3 ([[lucas2021analyzing]]). The loss is the squared distance to the target, [[The interpolation objective is squared distance to the target]].
- Smoothness is on the open interval $(0,1)$, with the curve extended to the endpoint $1$ at the target.
