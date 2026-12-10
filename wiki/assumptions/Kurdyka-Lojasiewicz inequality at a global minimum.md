---
type: assumption
summary: Near every global minimizer, the excess training loss is bounded by a constant times a power greater than one and at most three halves of the gradient norm.
axis: objective
source: "[[damian2021label]]"
locator: "Assumption 3"
review: draft
---

There are a constant and an exponent greater than one and at most three halves such that, near any global minimizer $\theta^\star$ of the training objective, the excess loss is at most the constant times the gradient norm raised to that exponent, whenever the excess loss is below a fixed threshold:

$$\mathcal{L}(\theta) - \mathcal{L}(\theta^\star) \le \kappa \, \lVert \nabla_\theta \mathcal{L}(\theta) \rVert^{1+\delta} \qquad \text{when } \mathcal{L}(\theta) - \mathcal{L}(\theta^\star) \le \varepsilon ,$$

with $\kappa > 0$, $0 < \delta \le 1/2$ and $\varepsilon > 0$. This is the Kurdyka–Łojasiewicz inequality at a global minimizer.

```quote
Let $\theta^{*}$ be any global minimizer of $L$. Then there exist $\epsilon_{KL}>0,\mu>0$ and $0<\delta\leq 1/2$ such that if $L(\theta)-L(\theta^{*})\leq\epsilon_{KL}$, then $L(\theta)-L(\theta^{*})\leq\mu\|\nabla L(\theta)\|^{1+\delta}$.
```

> [!notation]
> - $\delta$ — the exponent of the Kurdyka–Łojasiewicz inequality, greater than zero and at most one half.
> - $\kappa$ — the constant of the Kurdyka–Łojasiewicz inequality.
> - $\varepsilon$ — the threshold on the excess loss below which the inequality holds.

## Remarks

- The source writes the constant as `μ`, the threshold as `ε_KL`, and the objective as `L`; this wiki writes $\kappa$, $\varepsilon$ and $\mathcal{L}$.
- The inequality excludes regions where the loss is very flat relative to its gradient. The source notes that it holds for some exponent for every analytic function on a compact domain, and that the exponent is one only under the much stronger Polyak–Łojasiewicz condition.
- It is a condition on the objective near its minima and not on the whole parameter space.