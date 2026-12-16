---
type: assumption
summary: "The mask ratio of the masked pretraining task is between one half and one."
axis: objective
source: "[[zhang2026theoretical]]"
locator: "Theorem 11"
review: draft
---

The fraction of patch positions masked, the mask ratio $\rho$, satisfies

$$\frac{1}{2} \le \rho \le 1.$$

```quote
Let $r=\frac{M}{N+M}$ be the ratio of shared patches in each class, and $\rho$ the mask ratio satisfying $0<\rho<1$. When $r^{K}<\frac{1}{12}$ and $0.5\leq\rho\leq 1$, with a larger mask ratio, the label error ($\alpha$) increases monotonically, the residual eigenvalues ($\sum\lambda_{i}^{2}$) decrease monotonically, and the downstream error bound decreases first and then increases. Besides, the upper bound for $\operatorname{Pr}(y(\bar{x})\neq p_{f}^{\prime}(\bar{x}))$ achieves its minimum value when $0.5<\rho<1$.
```

> [!notation]
> - $\rho$ — the mask ratio, the fraction of positions placed in the masked view.

## Remarks

- The condition keeps the analysis on the side of the masking ratio where most positions are masked, which is the regime of the high masking ratios used in MAE (He et al., 2022).
- Increasing the mask ratio beyond one half lowers the residual eigenvalues but raises the label error; the source proves that the downstream bound is minimized strictly inside $(1/2, 1)$. The residual eigenvalues here are the sum of squared residual eigenvalues of the augmentation graph.
