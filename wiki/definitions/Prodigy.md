---
type: definition
kind: procedure
family: optimizer
summary: A learning-rate-free optimizer that divides by the accumulated squared gradients weighted by the current lower bound on the distance to the solution.
axis: algorithm
source: "[[mishchenko2023prodigy]]"
locator: "Section 2 and Algorithm 1"
order: first
adaptive: no
momentum: none
decoupled-weight-decay: no
state-per-parameter: 1
update-geometry: euclidean
review: draft
---

**Prodigy** is a modification of [[D-Adaptation]] in which the lower bound $\delta_t$ on the [[Distance to the solution|distance to the solution]] also weights the accumulated gradients, so that the step size grows with the bound instead of being divided by the unweighted sum of squared gradient norms. With a weight $\rho_t \ge 1$ that is non-decreasing in $t$ and equals one by default, it starts from $\theta_0$ and $\delta_0 > 0$ and iterates

$$h_t = \frac{\delta_t^2 \, \rho_t}{\sqrt{\delta_t^2 G^2 + \sum_{i=0}^{t} \delta_i^2 \rho_i^2 \lVert g_i \rVert^2}} , \qquad \theta_{t+1} = \theta_t - h_t \, g_t ,$$

$$\hat\delta_{t+1} = \frac{\sum_{i=0}^{t} h_i \langle g_i , \theta_0 - \theta_i \rangle}{\lVert \theta_{t+1} - \theta_0 \rVert} , \qquad \delta_{t+1} = \max\bigl( \delta_t , \hat\delta_{t+1} \bigr) ,$$

and returns the weighted average of the iterates, $\hat\theta = \frac{1}{T+1} \sum_t h_t \, \theta_t$, with the step sizes $h_t$ as weights. The dual-averaging version takes $\rho_t = \delta_t^2$, divides the accumulated weighted gradients by the square root of the sum of their accumulated squared norms and $\rho_{t+1} G^2$, and returns the average of the iterates weighted by $\rho_t$ (Algorithm 2).

```quote
To understand how we can improve upon D-Adaptation, let us take a closer look at some details of its analysis. In D-Adapted Dual Averaging, the gradient at iteration $k$ is scaled with weight $\lambda_{k}$. This leads to the error term: [...] The required modification is thus clear: since the error terms are now $d_{i}^{2}\|g_{i}\|^{2}$ instead of $\|g_{i}\|^{2}$, the new adaptive step size should be
```

> [!notation]
> - $\delta_t$ — the lower bound on the distance to the solution that the method holds at step $t$; $\delta_0$ is its initial value.
> - $g$ — a subgradient of the objective at the current parameters.
> - $h_t$ — the step size of the gradient-descent version at step $t$.
> - $\rho_t$ — the weight of step $t$ in the accumulated gradients, one by default.
> - $T$ — the number of steps taken so far.
> - $G$ — the Lipschitz constant of the objective: the bound on the norm of its subgradients.

## Remarks

- The source writes the bound `d_k`, the step size `η_k` and the weights `λ_k`; the wiki writes $\delta_t$, $h_t$ and $\rho_t$, because $\eta$ is the learning rate and $\lambda$ the strength of a penalty.
- The step size of Prodigy is provably larger than the AdaGrad step size of D-Adaptation, since $\delta_t$ is non-decreasing (Section 2).
- The source studies an Adam-like version, with exponential moving averages and per-coordinate step sizes, as Algorithm 3 and uses it in every deep learning experiment. That version is not what the definition above describes.
