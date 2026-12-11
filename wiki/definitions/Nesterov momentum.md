---
type: definition
kind: procedure
family: optimizer
summary: "Nesterov's accelerated gradient: momentum whose gradient is taken at the parameters, extrapolated by the velocity beyond an auxiliary iterate."
axis: algorithm
source: "[[yan2018unified]]"
locator: "Eqs. (7) and (8)"
order: first
adaptive: no
momentum: nesterov
decoupled-weight-decay: no
state-per-parameter: 1
update-geometry: euclidean
review: draft
---

**Nesterov momentum**, or Nesterov's accelerated gradient (NAG), is the momentum update whose gradient is taken at the parameters, which are extrapolated by the velocity beyond an auxiliary iterate. It keeps the parameters $\theta_t$ and an auxiliary iterate $\nu_t$, with $\nu_0 = \theta_0$, and iterates

$$\nu_{t+1} = \theta_t - \eta \, \nabla_\theta \mathcal{L}(\theta_t), \qquad \theta_{t+1} = \nu_{t+1} + \beta(\nu_{t+1} - \nu_t).$$

With the velocity $v_t = \nu_t - \nu_{t-1}$ and $v_0 = 0$ this is equivalently

$$v_{t+1} = \beta \, v_t - \eta \, \nabla_\theta \mathcal{L}(\nu_t + \beta \, v_t), \qquad \nu_{t+1} = \nu_t + v_{t+1},$$

where the parameters are $\theta_t = \nu_t + \beta v_t$. Here $\mathcal{L}$ is the training objective, $\eta > 0$ is the learning rate and $\beta \in [0, 1)$ is the momentum parameter. Since $v_t = \nu_t - \nu_{t-1}$, the gradient is evaluated at $\nu_t + \beta(\nu_t - \nu_{t-1})$, a partial momentum step ahead of the auxiliary iterate; at $\beta = 0$ the parameters and the auxiliary iterate coincide, and the update is [[Gradient descent (definition)|gradient descent]]. The source writes the stochastic version, SNAG, with a stochastic gradient, and gives it both in this velocity form and as the two-step update above.

```quote
Based on NAG Nesterov (2004), the update of stochastic NAG (SNAG) consists of the two steps below for $k=0,\ldots,$:

$$\text{SNAG:}\quad\left\{\begin{aligned} \mathbf{y}_{k+1}&=\mathbf{x}_{k}-\alpha\mathcal{G}(\mathbf{x}_{k};\xi_{k})\\
\mathbf{x}_{k+1}&=\mathbf{y}_{k+1}+\beta(\mathbf{y}_{k+1}-\mathbf{y}_{k}),\end{aligned}\right.$$

with $\mathbf{y}_{0}=\mathbf{x}_{0}$.
By introducing $\mathbf{v}_{k}=\mathbf{y}_{k}-\mathbf{y}_{k-1}$ with $\mathbf{v}_{0}=0$, the above update can be equivalently written as

$$\text{SNAG:}\quad\left\{\begin{aligned} \mathbf{v}_{k+1}&=\beta\mathbf{v}_{k}-\alpha\mathcal{G}(\mathbf{y}_{k}+\beta\mathbf{v}_{k};\xi_{k})\\
\mathbf{y}_{k+1}&=\mathbf{y}_{k}+\mathbf{v}_{k+1}.\end{aligned}\right.$$
```

> [!notation]
> - $\beta$ — the momentum parameter, a number in $[0,1)$.
> - $\nu_t$ — the auxiliary iterate at step $t$, with $\nu_0 = \theta_0$; the source writes it `y_k`.
> - $v_t$ — the velocity at step $t$, $v_t = \nu_t - \nu_{t-1}$, with $v_0 = 0$.

## Remarks

- The source writes the parameters as `x`, the auxiliary iterate as `y`, the velocity as `v`, the learning rate as `α`, the momentum parameter as `β`, and the stochastic gradient as `G(x_k; ξ_k)`; this note writes $\theta$, $\nu$, $v$, $\eta$, $\beta$ and $\nabla_\theta \mathcal{L}$, and the quote keeps the source's letters.
- The source calls the update stochastic NAG (SNAG) and attributes the method to Nesterov; it notes that one might argue that the difference between the two lies at the point at which the gradient is evaluated, and then gives a different unified view of the three methods (Section 3.2).
- The two forms are the same update: with `v_k = y_k - y_{k-1}` the parameters `x_k` of the first form are `y_k + β v_k`, the extrapolated point at which the second form takes the gradient (Section 3.2, Eqs. (7) and (8)).
- In [[Heavy ball momentum]] the velocity is the difference of consecutive parameters, $v_t = \theta_t - \theta_{t-1}$, and the update advances the parameters directly; here the velocity is the difference of consecutive auxiliary iterates, and the parameters are the extrapolated point $\theta_t = \nu_t + \beta v_t$. The source notes that one might argue the difference lies at the point at which the gradient is evaluated, and gives a unified view of the three methods (Section 3.2). The two-step form is recorded in [[Nesterov accelerated gradient update]].
- The source's experiments use a constant momentum parameter of 0.9 and a step size that is reduced during training; the definition above has no schedule, and the source's convergence bounds are for the stochastic version with a bounded gradient and bounded gradient variance (Section 5.1, Theorems 1 and 2).
