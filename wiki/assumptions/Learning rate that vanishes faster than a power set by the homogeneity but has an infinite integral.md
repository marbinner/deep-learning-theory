---
type: assumption
summary: The learning rate at time t is o(t to the power 1/L - 1) for a network homogeneous of order L, and its integral over all time is infinite.
axis: algorithm
source: "[[gronich2026implicit]]"
locator: "Section 2.3, (LR-MSD)"
review: draft
---

The network is homogeneous of order $L \ge 1$, and the learning rate $\eta(t)$ at time $t$ satisfies

$$\eta(t) = o\bigl( t^{\frac{1}{L} - 1} \bigr) \quad \text{as } t \to \infty \qquad \text{and} \qquad \int_0^\infty \eta(t) \, \mathrm{d}t = \infty .$$

The learning rate has to fall, but not so fast that the parameters stop moving.

```quote
$\eta(t)$ satisfies $\int_{0}^{\infty}\eta(t)dt=\infty$ and $\eta(t)\leq\mathrm{o}\left(t^{\frac{1}{L}-1}\right)$, where $L\geq 1$ is from (M2). [...] We also point out that the extensively studied harmonic learning rate schedule $\eta(t)=\frac{1}{t}$ satisfies the assumptions for any $L>1$.
```

## Remarks

- For $L = 1$, a linear predictor, the condition is $\eta(t) \to 0$ with an infinite integral. For a deep network the bound is close to $1/t$: a network of order four needs a learning rate below $t^{-3/4}$. The source uses $t^{-0.8}$ in its experiments.
- The condition excludes a constant learning rate for every $L$.
- It makes the parameters grow so slowly that the gradient changes little over the memory of the momentum. That is how the source shows that the momentum ends up parallel to the gradient.
