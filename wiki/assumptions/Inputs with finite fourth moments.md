---
type: assumption
summary: The distribution of the inputs has finite moments up to the fourth order, so that the feature map of a sigmoid network is differentiable with a bounded Lipschitz differential.
axis: data
source: "[[chizat2018global]]"
locator: "Proposition 4.2"
review: draft
---

The marginal distribution of the inputs has finite moments up to order four. The source states the order as $\min\{4,2d-2\}$ in its dimension $d$ of the lifted parameter space, which is the input dimension plus two, one for the output weight and one for the bias; for every input dimension at least one this is the fourth moment. The condition is what makes the feature map of a sigmoid network differentiable with a bounded Lipschitz differential, which is what the gradient flow needs.

```quote
Assume that $\rho_{x}$ has finite moments up to order $\min\{4,2d-2\}$, that the support of $\mu_{0}$ is $\{0\}\times\Theta$ and that boundary condition 3.4-(iii)-(a) holds.
```

## Remarks

- The source needs the moments to bound the derivatives of the sigmoid along the trajectory; a distribution with heavier tails is not covered ([[chizat2018global]], Appendix D.3).
- [[Data with finite moments of every order]] is a stronger condition: it implies this one, so every result proved under it also holds here.
