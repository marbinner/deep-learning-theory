---
type: assumption
summary: For a short time after initialization the square of every coordinate of the gradient is above a positive constant, so that Adam without a stability constant never divides by zero.
axis: initialization
source: "[[gronich2026implicit]]"
locator: "Section 2.3, (A1)"
review: draft
---

There are constants $\tau > 0$ and $\varrho > 0$, which may be arbitrarily small, such that for every coordinate $j$ and almost every time $t \in [0, \tau]$ the $j$-th coordinate of the gradient $g_t$ of the training loss has a square above $\varrho$.

> [!notation]
> - $g_t$ — the gradient of the training loss at time $t$.
> - $\tau$ — the length of the initial time interval.
> - $\varrho$ — the lower bound on the squares of the gradient's coordinates.

```quote
To discuss Adam without the stability constant and guarantee that $\mathbf{v}_{t}[j]>0$ for all $j\in[p]$, which is required to prevent division by zero, we introduce the following technical assumption regarding the initialization. [...] There exist $\tau>0,\rho>0$ such that for all $j\in[p]$ and for almost any $t\in[0,\tau]$, we have $\mathbf{g}_{t}[j]^{2}>\rho$. These $\tau$ and $\rho$ may be arbitrarily small.
```

## Remarks

- For a network that is continuously differentiable in its parameters, the gradient is continuous in time. The condition then says that no coordinate of the gradient is zero at the initialization.
- It fails when a weight cannot influence the loss at the start, for example a first-layer weight that reads a pixel that is zero in every training image.
