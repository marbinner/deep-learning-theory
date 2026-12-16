---
type: assumption
summary: The same-sample divergence counterexample uses the DSEG step sizes with logarithmic extrapolation step and linearly decaying update step.
axis: algorithm
source: "[[yoon2026same]]"
locator: "Section 4.2, Theorem 4.2"
review: draft
---

For a fixed $0<\kappa<1/10$ and a sufficiently large $k_0$, the extrapolation and update step sizes are

$$\hat\gamma_k=\frac{1}{\log(k+k_0)}, \qquad \gamma_k=\frac{\kappa}{k+k_0},$$

which satisfy the asymmetric DSEG conditions. The source writes the parameter $\kappa$ as `\eta`.

```quote
#### 4.2 .

For every fixed $0<\eta<\frac{1}{10}$,
there exists a stochastic VIP on ${\mathcal{X}}=\mathbb{R}^{2}$ satisfying
Assumptions 2.1, 2.3
and 2.4 with unique solution $x_{\star}=0$, and a sufficiently large $k_{0}>1$ such that for every $x_{0}\neq 0$, S-SEG with step-sizes
$\hat{\gamma}_{k}=\frac{1}{\log(k+k_{0})},\gamma_{k}=\frac{\eta}{k+k_{0}}$,
which satisfy (DSEG), exhibits $\left\|x_{k}\right\|\to\infty$ almost surely.
```

> [!notation]
> - $\hat\gamma_k$, $\gamma_k$ — the extrapolation and update step sizes at step $k$.
> - $\kappa$ — a fixed parameter of the DSEG step-size schedule; here $0<\kappa<1/10$; the source writes `\eta`.
> - $k_0$ — a positive integer chosen sufficiently large for the construction.
