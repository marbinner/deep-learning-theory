---
type: assumption
summary: The step sizes decrease polynomially as a constant times the step plus an offset, to a power in (0, 1].
axis: algorithm
source: "[[yang2026implicit]]"
locator: "Assumption 5, Eq. (11)"
review: draft
---

The step sizes decrease polynomially: there are $\eta_0 > 0$, $t_0 \ge 1$ and an exponent $a \in (0, 1]$ with

$$\eta_t = \eta_0 \, (t + t_0)^{-a} .$$

```quote
Polynomially decaying stepsizes of the form
(11) are standard in analyses of convergence and
implicit bias for normalized and adaptive optimization methods
(Zhang et al. 2024; Fan et al. 2025; Li et al. 2026).
```

> [!notation]
> - $t_0$ — the offset of the schedule, at least one, which keeps the step size finite at $t = 0$.
> - $a$ — the step-size exponent, in $(0, 1]$: the power with which the step size decays.
> - $\eta_0$ — the step-size scale: the step size at $t = -t_0$, up to the exponent.

## Remarks

- The source calls this form standard in analyses of convergence and implicit bias of normalized and adaptive methods.
- The exponent sets the rate: for the results of [[yang2026implicit]] the bound decays like $(1+t)^{-(1-a)/(L-1)}$ for $0 < a < 1$ and only logarithmically at $a = 1$, where $L$ is the homogeneity degree of the mirror potential; at degree two the rate carries an extra logarithmic factor, $\log(\mathrm{e}+t)/(1+t)^{1-a}$ for $0 < a < 1$.
- [[Step sizes decreasing as the inverse square root of the step]] is the case $a = 1/2$ of this schedule.