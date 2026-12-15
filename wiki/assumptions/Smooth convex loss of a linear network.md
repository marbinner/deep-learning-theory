---
type: assumption
summary: "The training objective of a deep linear network factors through a smooth convex function of the composite weight matrix."
axis: objective
source: "[[trager2020pure]]"
locator: "Proposition 10"
review: draft
---

For a [[Deep linear network (definition)|deep linear network]], the training objective is of the form

$$\mathcal{L}(\theta) = \mathcal{J}\bigl(\overline{W}\bigr), \qquad \overline{W} = W^{(L)} W^{(L-1)} \cdots W^{(1)} \in \mathbb{R}^{c \times d},$$

where $\mathcal{J}$ is a smooth convex function on the space of linear maps from $\mathbb{R}^d$ to $\mathbb{R}^c$. The source states its results for this objective written as `\ell\circ\mu_{\bm{d}}`, with `\ell` smooth and convex and `\mu_{\bm{d}}` the matrix multiplication map.

```quote
#### Proposition 10 .

Let $\ell$ be any smooth convex function, and let $L=\ell\circ\mu_{\bm{d}}$. If $\theta$ is a non-global local minimum for $L$, then necessarily $\mathrm{rk}(\overline{W})=r$ (so $\theta$ is a pure critical point). In particular, $L$ has non-global minima if and only if $\ell|_{\mathcal{M}_{r}}$ has non-global minima.
```

> [!notation]
> - $\mathcal{J}$ — the smooth convex function of the composite linear map that defines the objective.
> - $\overline{W}$ — the composite matrix $W^{(L)}\cdots W^{(1)}$ of the deep linear network.
> - $Q_0$ — the target matrix in the squared Euclidean loss example.

## Remarks

- The source's quote also states the conclusion of [[Non-global local minima of a linear network with a smooth convex loss are pure]]; it is quoted here because it is the passage in which the smooth convex assumption is stated.
- The source uses $L$ for the objective and $\ell$ for the convex function on matrices; this wiki reserves $L$ for depth and writes $\mathcal{L}$ and $\mathcal{J}$.
- The squared Euclidean loss on the composite matrix is one such objective, with $\mathcal{J}(\overline{W}) = \lVert \overline{W} - Q_0 \rVert^2$ for a target matrix $Q_0$; the source allows any smooth convex $\mathcal{J}$.
