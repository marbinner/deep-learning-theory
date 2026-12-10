---
type: assumption
summary: The training objective takes values above a finite smallest value, so that the gap between the objective at a point and its smallest value is finite.
axis: objective
source: "[[rotaru2024exact]]"
locator: "Section 1.1"
review: draft
---

The training objective $\mathcal{L}$ takes values above a finite constant $L_\star$, its infimum over the parameters:

$$\inf_{\theta} \mathcal{L}(\theta) = L_\star > -\infty .$$

The gap $\mathcal{L}(\theta) - L_\star$ between the objective at a point and this smallest value is then finite at every point, and it is the numerator in which the exact rates of gradient descent on smooth objectives are stated. The source assumes no more than this: it writes `f_{*}` for the infimum, says that it is finite, and does not assume that a minimizer exists.

```quote
The constraint on the stepsize values ensures a decrease in the function value after a single iteration. [...] We assume the function $f$ to be bounded from below and denote $f_{*}{}\coloneqq{}\inf_{x}f(x)>-\infty$. [...] In the nonconvex case, where first-order methods cannot guarantee convergence to a global minimizer, analysis focuses on the stationarity measure $\min_{0{}\leq{}i{}\leq{}N}\{\|\nabla f(x_{i})\|^{2}\}$, typically bounded in terms of the initial optimality global gap $f(x_{0})-f_{*}$, or, when $f_{*}$ is unknown, by the observable decrease $f(x_{0})-f(x_{N})$.
```

## Remarks

- The source writes the objective `f` and its smallest value `f_{*}`; the wiki writes $\mathcal{L}$ and $L_\star$, since $f$ is the target function in this wiki. The symbol is declared by the statements that use it, as the three notes that use it declare it in the same words.
- A strongly convex objective is bounded below by its value at its minimizer, so [[Strong convexity of the training objective]] implies this condition. A convex objective that is not strongly convex can approach its infimum without reaching it, and a bound stated in the gap needs this condition anyway.
- The condition rules out an objective that decreases without limit; it says nothing about where the minimizers of the objective are, and nothing about whether one exists.
- Where $L_\star$ is not known, a bound may be written in the observable decrease of the objective from its first iterate to its last instead, which the source says differs only by a $+1$ in the denominator.
