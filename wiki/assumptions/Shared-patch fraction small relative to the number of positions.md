---
type: assumption
summary: "In the two-class patch model the fraction of shared patches raised to the number of positions is below one twelfth."
axis: data
source: "[[zhang2026theoretical]]"
locator: "Theorem 11"
review: draft
---

In the [[Two-class patch model with shared patches]], let $r = M/(N+M)$ be the fraction of shared patches at each position and $T$ the number of patch positions (the source writes $K$). The model parameters satisfy that the number $r$ raised to the power $T$ is below one twelfth.

```quote
Let $r=\frac{M}{N+M}$ be the ratio of shared patches in each class, and $\rho$ the mask ratio satisfying $0<\rho<1$. When $r^{K}<\frac{1}{12}$ and $0.5\leq\rho\leq 1$, with a larger mask ratio, the label error ($\alpha$) increases monotonically, the residual eigenvalues ($\sum\lambda_{i}^{2}$) decrease monotonically, and the downstream error bound decreases first and then increases. Besides, the upper bound for $\operatorname{Pr}(y(\bar{x})\neq p_{f}^{\prime}(\bar{x}))$ achieves its minimum value when $0.5<\rho<1$.
```

> [!notation]
> - $r$ — the fraction of shared patches, $M/(N+M)$.
> - $N$ — the number of class-specific patches at each position; $N_k$ is this number at position $k$.
> - $M$ — the number of shared patches at each position; $M_k$ is this number at position $k$.
> - $T$ — the number of patch positions; the source writes `K`.
> - $\rho$ — the mask ratio.
> - $\zeta$ — the label error of the model; the source writes `\alpha`.

## Remarks

- The condition says that with enough patch positions, a whole view is unlikely to agree between the two classes through shared patches alone, so the model has a meaningful class signal.
- The source uses this condition together with a mask ratio between one half and one in its analysis of the mask-ratio tradeoff.
