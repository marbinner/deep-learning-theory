---
type: assumption
summary: "Every two-dimensional projection of the input has a density bounded below by a positive constant on a ball around the origin."
axis: data
source: "[[frei2020agnostic]]"
locator: "Assumption 3.2"
implies: ["[[Marginal spread on the planes spanned by the iterate and the target]]"]
models: ["[[Learning a single neuron]]"]
review: draft
---

There exist constants $\alpha, \beta > 0$ such that for every pair of distinct vectors $w$ and $u$, the marginal distribution of the input on the plane spanned by $w$ and $u$ has a density $h_{w,u}$ satisfying

$$h_{w,u}(z) \ge \beta \qquad \text{for every } z \in \mathbb{R}^2 \text{ with } \lVert z \rVert \le \alpha.$$

```quote
There exist constants $\alpha,\beta>0$ such that the following holds. For any $w\neq u$, denote by $\mathcal{D}_{w,u}$ the marginal distribution of $\mathcal{D}$ on $\mathrm{span}(w,u)$, viewed as a distribution over $\mathbb{R}^{2}$, and let $p_{w,u}$ be its density function. Then $\inf_{z\in\mathbb{R}^{2}:\left\|z\right\|\leq\alpha}p_{w,u}(z)\geq\beta$.
```

> [!notation]
> - $\alpha$ — the radius of the ball around the origin on which every two-dimensional marginal is bounded below.
> - $\beta$ — the lower bound on the two-dimensional marginal density on that ball.
> - $u$ — the second direction, together with $w$, of the plane on which the marginal is taken.
> - $v$ — the weight vector of the target single neuron, in the comparison with [[yehudai2020learning]].
> - $h_{w,u}$ — the density of the marginal of the input on the plane spanned by $w$ and $u$. The source writes it `p_{w,u}`; this note writes $h_{w,u}$ because $p$ is the number of trainable parameters.
> - $z$ — a point of that two-dimensional plane.

## Remarks

- The source writes the marginal as $\mathcal{D}_{w,u}$ and its density as `p_{w,u}`; this note writes the density as $h_{w,u}$ and a point of the plane as $z$.
- The source notes that the condition covers log-concave distributions such as the Gaussian and the uniform distribution, with $\alpha$ and $\beta$ of order one (Section 3).
- [[yehudai2020learning]] states the same lower bound as part of Assumption 4.1(1), on the planes spanned by an iterate $w$ and the target $v$, rather than on every pair of distinct directions ([[Marginal spread on the planes spanned by the iterate and the target]]).
