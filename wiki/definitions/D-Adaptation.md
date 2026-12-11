---
type: definition
kind: procedure
family: optimizer
summary: A learning-rate-free optimizer that sets its step size from a growing lower bound on the distance from the start to a minimizer.
axis: algorithm
source: "[[defazio2023dadaptation]]"
locator: "Section 2 and Algorithm 1"
order: first
adaptive: no
momentum: none
decoupled-weight-decay: no
state-per-parameter: 1
update-geometry: euclidean
review: draft
---

**D-Adaptation** sets the step size of a first-order method from a lower bound $\delta_t$ on the [[Distance to the solution|distance to the solution]] $D$, which it raises as the run proceeds. It starts from $\theta_0$ and $\delta_0 > 0$, sets $s_0 = 0$, takes a subgradient $g_t \in \partial \mathcal{L}(\theta_t)$ at each step, and iterates

$$s_{t+1} = s_t + \delta_t \, g_t , \qquad \gamma_{t+1} = \frac{1}{\sqrt{\sum_{i=0}^{t} \lVert g_i \rVert^2}} ,$$

$$\hat\delta_{t+1} = \frac{\gamma_{t+1} \lVert s_{t+1} \rVert^2 - \sum_{i=0}^{t} \gamma_i \, \delta_i^2 \lVert g_i \rVert^2}{2 \lVert s_{t+1} \rVert} , \qquad \delta_{t+1} = \max\bigl( \delta_t , \hat\delta_{t+1} \bigr) ,$$

$$\theta_{t+1} = \theta_0 - \gamma_{t+1} \, s_{t+1} ,$$

and returns the weighted average of the iterates over the steps taken so far, $\hat\theta = \bigl( \sum_t \delta_t \bigr)^{-1} \sum_t \delta_t \, \theta_t$. The bound $\hat\delta_{t+1}$ is derived from the inequality $\sum_t \delta_t \bigl( \mathcal{L}(\theta_t) - \mathcal{L}(\theta^\star) \bigr) \ge 0$ together with an upper bound on the same weighted sum, so it involves only quantities the run has seen. An estimate that is negative or below $\delta_t$ leaves the bound where it was, so $\delta_t$ never decreases.

```quote
Our proposed approach is a simple modification of the AdaGrad step size applied to weighted dual averaging, together with our key innovation: $D$ lower bounding. At each step, we construct a lower bound $\hat{d}_{k}$ on $D$ using empirical quantities. If this bound is better (i.e. larger) than our current best bound $d_{k}$ of $D$, we use $d_{k}=\hat{d}_{k}$ in subsequent steps.
```

> [!notation]
> - $\delta_t$ — the lower bound on the distance to the solution that the method holds at step $t$; $\delta_0$ is its initial value.
> - $g$ — a subgradient of the objective at the current parameters.
> - $s_t$ — the accumulated sum of the weighted subgradients up to step $t$.
> - $\gamma_t$ — the step-size factor at step $t$, the inverse square root of the accumulated squared gradient norms.

## Remarks

- The source writes the bound `d_k` and its initial value `d_0`; the wiki writes $\delta_t$, because $d$ is the input dimension.
- The source gives two ways to compute the estimate $\hat\delta_{t+1}$, which it calls Option I and Option II and shows to have the same theoretical properties; the definition above is Option I.
- The initial bound $\delta_0$ is the only input of the method besides the starting point. The source uses values from $10^{-8}$ to $10^{-6}$ in practice and reports that values as small as $10^{-16}$ work (Section 4.2).
- The source applies the same rule on top of gradient descent, coordinate-wise AdaGrad, SGD and Adam (Algorithms 2 to 5). Those variants are not what the definition above describes.
