---
type: assumption
aliases: ["Bounded initial suboptimality", "Bounded initial optimality gap"]
summary: The value of the training objective at the starting point exceeds its smallest value by at most a constant Delta.
axis: objective
source: "[[arjevani2023lower]]"
locator: "Section 1, Eq. (3)"
implies: ["[[Objective bounded below by its smallest value]]"]
review: draft
---

The training objective $\mathcal{L}$ is evaluated at an initial parameter $\theta_0$ and is bounded below, with the gap between its value there and its infimum at most a constant $\Delta > 0$:

$$\mathcal{L}(\theta_0) - \inf_{\theta} \mathcal{L}(\theta) \le \Delta .$$

The infimum is finite as a consequence, so [[Objective bounded below by its smallest value]] holds with $L_\star := \inf_\theta \mathcal{L}(\theta)$.

```quote
We make the standard assumption that
the objective $F$ has bounded initial
subobtimality
and Lipschitz gradient:

$$F(x^{(0)})-\inf_{x}F(x)\leq{}\Delta~~~\text{and}~~~\left\|\nabla{}F(x)-\nabla{}F(y)\right\|\leq{}L\cdot\left\|x-y\right\|~~\forall{}x,y\in\mathbb{R}^{d}.$$

(3)
```

> [!notation]
> - $\Delta$ — the upper bound on the initial suboptimality: the gap between the value of the objective at $\theta_0$ and its infimum.

## Remarks

- The source writes the objective `F`, the initial point `x^{(0)}` and the bound `\Delta`; the wiki writes $\mathcal{L}$, $\theta_0$ and $\Delta$. The quoted passage states the initial gap together with Lipschitz continuity of the gradient; this condition records only the gap, while [[Lipschitz gradient of the training objective]] records the smoothness separately.
- The condition bounds the value at the starting point relative to the smallest value, not the distance from the starting point to a minimizer. A different condition in the literature bounds the initial distance, and the source notes that for nonconvex classes both lead to the same dependence on the target accuracy ([[carmon2021lower]], Section 7.1).
