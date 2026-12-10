---
type: definition
kind: procedure
summary: One-pass stochastic gradient descent whose parameter is constrained to the unit sphere, with a projection after every step.
axis: algorithm
source: "[[benarous2021online]]"
locator: "Eq. (1.2) and Section 1.2"
implies: ["[[One-pass SGD]]"]
review: draft
---

**Spherical online SGD** is one-pass stochastic gradient descent whose parameter is constrained to the unit sphere: at step $t$ it draws a fresh example $(x_t, y_t)$ and sets

$$\theta_t = \frac{\theta_{t-1} - \eta \nabla_\theta \mathcal{L}(\theta_{t-1}; x_t, y_t)}{\lVert \theta_{t-1} - \eta \nabla_\theta \mathcal{L}(\theta_{t-1}; x_t, y_t) \rVert},$$

where $\eta$ is the learning rate and $\nabla_\theta$ is the gradient restricted to the sphere: the derivative in $\mathbb{R}^d$ minus its radial component.

```quote
Let $X_{t}$ denote the output of the algorithm at time $t$, and let $\delta>0$ denote a step size parameter. The sequence of outputs of the algorithm are then given by the following procedure: $$\begin{cases}X_{0}=&x_{0}\\ \tilde{X}_{t}=&X_{t-1}-\frac{\delta}{N}\nabla\mathcal{L}_{N}(X_{t-1};Y^{t})\\ X_{t}=&\frac{\tilde{X}_{t}}{\lvert\lvert\tilde{X}_{t}\rvert\rvert}\end{cases}\,,$$ where the initial point $x_{0}$ is possibly random, $x_{0}\sim\mu\in\mathcal{M}_{1}(\mathbb{S}^{N-1})$ and where $\nabla$ denotes the spherical gradient [...]
```

## Remarks

- The source writes the step size as `δ/N`, with `δ` its step-size parameter and `N` the dimension; this note writes the learning rate $\eta$ equal to that step-size parameter divided by the dimension, and the parameter $\theta_t$ in place of `X_t`.
- The source uses the spherical gradient, the derivative in the full space minus its radial component, and then projects onto the sphere. The note states both, so that the update is the source's and not a Euclidean gradient step that is only approximately the same.
- It is [[One-pass SGD]] with the parameter constrained to the sphere: every example is used once and each step is driven by the gradient of a single example.
