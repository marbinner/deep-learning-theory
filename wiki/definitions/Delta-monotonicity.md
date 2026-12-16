---
type: definition
kind: property
summary: A linear interpolation is Delta-monotonic if the loss rises by less than Delta between any two interpolation points in the forward direction.
source: "[[lucas2021analyzing]]"
locator: "Definition 1, Section 3.1"
review: draft
---

Consider the linear interpolation path $\theta_\alpha = \theta_0 + \alpha(\theta_T - \theta_0)$ with loss $\mathcal{L}$. For $\Delta \ge 0$, the path is **$\Delta$-monotonic** if for all $\alpha_1, \alpha_2 \in [0,1]$ with $\alpha_1 < \alpha_2$,

$$\mathcal{L}(\theta_{\alpha_2}) - \mathcal{L}(\theta_{\alpha_1}) < \Delta .$$

The quantity $\min \Delta$ is the smallest such bound, and is zero for a network with the [[Monotonic linear interpolation (definition)|monotonic linear interpolation]] property.

```quote
Consider a linear parameter interpolation parameterized by $\alpha,\bm{\theta}_{0}$, and $\bm{\theta}_{T}$ with corresponding loss function $\mathcal{L}$. The path is $\Delta$-monotonic for $\Delta\geq 0$ if for all $\alpha_{1},\alpha_{2}\in[0,1]$ with $\alpha_{1}<\alpha_{2}$, we have $\mathcal{L}(\alpha_{2})-\mathcal{L}(\alpha_{1})<\Delta$.
```

> [!notation]
> - $\Delta$ — the bound on the increase of the loss along the interpolation.
> - $T$ — the end of training.
> - $\alpha$ — the interpolation coefficient, in $[0,1]$.

## Remarks

- The source approximates the smallest $\Delta$ numerically by stepping along the path in fixed intervals and maximizing the positive gap $\mathcal{L}(\alpha_2) - \mathcal{L}(\alpha_1)$ (Section 3.1).
- The source writes $\mathcal{L}(\alpha)$ for $\mathcal{L}(\theta_\alpha)$.
