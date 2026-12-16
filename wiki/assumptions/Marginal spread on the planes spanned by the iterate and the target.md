---
type: assumption
summary: "Every marginal on the plane spanned by an iterate and the target has a density bounded below by a positive constant on a ball around the origin."
axis: data
source: "[[yehudai2020learning]]"
locator: "Assumption 4.1(1)"
models: ["[[Learning a single neuron]]"]
review: draft
---

There exist constants $\alpha, \beta > 0$ such that for every weight vector $w$ distinct from the target weight $v$, the marginal distribution of the input on the plane spanned by $w$ and $v$ has a density $h_{w,v}$ satisfying

$$h_{w,v}(z) \ge \beta \qquad \text{for every } z \in \mathbb{R}^2 \text{ with } \lVert z \rVert \le \alpha.$$

```quote
The distribution $\mathcal{D}$ satisfies the following: For any vector $\mathbf{w}\neq\mathbf{v}$, let $\mathcal{D}_{\mathbf{w},\mathbf{v}}$
denote the marginal
distribution of $\mathbf{x}$ on the subspace spanned by $\mathbf{w},\mathbf{v}$ (as a
distribution
over $\mathbb{R}^{2}$). Then any such distribution has a density function
$p_{\mathbf{w},\mathbf{v}}(\mathbf{x})$ such that $\inf_{\mathbf{x}:\|\mathbf{x}\|\leq\alpha}p_{\mathbf{w},\mathbf{v}}(\mathbf{x})\geq\beta$.
```

> [!notation]
> - $\alpha$ — the radius of the ball around the origin on which every two-dimensional marginal is bounded below.
> - $\beta$ — the lower bound on the two-dimensional marginal density on that ball.
> - $v$ — the weight vector of the target neuron.
> - $h_{w,v}$ — the density of the marginal of the input on the plane spanned by $w$ and $v$. The source writes it `p_{w,v}`; this note writes $h_{w,v}$ because $p$ is the number of trainable parameters.
> - $z$ — a point of that two-dimensional plane.

## Remarks

- The source writes the marginal as $\mathcal{D}_{w,v}$ and its density as `p_{w,v}`; this note writes the density as $h_{w,v}$ and a point of the plane as $z$.
- This is the condition of [[yehudai2020learning]], Assumption 4.1(1), on the subspaces spanned by an iterate $w$ and the target $v$; the stronger condition on every pair of distinct directions is [[Marginal spread of the input distribution]].
