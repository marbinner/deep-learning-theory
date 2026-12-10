---
type: assumption
summary: The target is a continuous map from a compact subset of the input space to the output space, with no structure assumed beyond continuity.
axis: target
source: "[[park2020minimum]]"
locator: "Section 2"
review: draft
---

The target is a continuous map $f^\star \colon \mathcal{K} \to \mathbb{R}^c$ from a compact subset $\mathcal{K}$ of $\mathbb{R}^d$ to the output space, and the approximation is measured in the uniform norm

$$\lVert f - f^\star \rVert_\infty = \sup_{x \in \mathcal{K}} \lVert f(x) - f^\star(x) \rVert .$$

Nothing is assumed of the smoothness of the target beyond continuity, and the output may have more than one coordinate.

> [!notation]
> - $\mathcal{K}$ — the compact subset of $\mathbb{R}^d$ on which the target is approximated.
> - $c$ — the output dimension, the number of entries of a label $y$.

```quote
For a domain $\mathcal{X}\subseteq\mathbb{R}^{d_{x}}$ and a codomain $\mathcal{Y}\subseteq\mathbb{R}^{d_{y}}$, we define $C(\mathcal{X},\mathcal{Y})$ to be the class of continuous functions from $\mathcal{X}$ to $\mathcal{Y}$, endowed with the uniform norm: $\left\|{f}\right\|_{\infty}:=\sup_{x\in\mathcal{X}}\left\|{f(x)}\right\|_{\infty}$.
```

## Remarks

- The scalar case is [[Continuous target on a compact set]], which is a condition of its own; this note is the vector-valued condition that the results with more than one output use.
- The source writes the domain of the target as `\mathcal{X}` and the codomain as `\mathcal{Y}`, and the input dimension as `d_x` and the output dimension as `d_y`; this wiki writes $\mathcal{K}$, $\mathbb{R}^c$, $d$ and $c$.
- Compactness makes the target bounded and uniformly continuous, so the supremum norm is finite and the approximation is uniform over the whole domain.
