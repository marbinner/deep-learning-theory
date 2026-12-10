---
type: assumption
aliases: [NAG with a constant momentum parameter, Nesterov accelerated gradient]
summary: "Nesterov's accelerated gradient with a constant momentum parameter: a two-step update whose gradient correction sets it apart from the heavy ball update."
axis: algorithm
source: "[[liu2022provable]]"
locator: "Section 3.2, Eq. (6)"
review: draft
---

Nesterov's accelerated gradient (NAG) with a constant momentum parameter $\beta$ keeps the parameters $\theta_t$ and an auxiliary point $\nu_t$, with $\nu_0 = \theta_0$, and iterates

$$\nu_{t+1} = \theta_t - \eta \nabla_\theta \mathcal{L}(\theta_t), \qquad \theta_{t+1} = \nu_{t+1} + \beta (\nu_{t+1} - \nu_t),$$

which without the auxiliary point is

$$\theta_{t+1} = \theta_t + \beta (\theta_t - \theta_{t-1}) - \eta \nabla_\theta \mathcal{L}(\theta_t) - \beta \eta \bigl(\nabla_\theta \mathcal{L}(\theta_t) - \nabla_\theta \mathcal{L}(\theta_{t-1})\bigr).$$

Compared with the [[Heavy Ball update|heavy ball update]], NAG has the extra term $-\beta\eta\bigl(\nabla_\theta \mathcal{L}(\theta_t) - \nabla_\theta \mathcal{L}(\theta_{t-1})\bigr)$, the difference of two consecutive gradients, which the source calls the gradient correction. The momentum parameter is $\beta \in [0, 1)$.

```quote
Given the initial parameters $\bm{\theta}_{0}$ and $\mathbf{v}_{0}=\bm{\theta}_{0}$, [...] NAG involves the update procedures in two steps [...] Compared with HB (3), NAG has an additional term $\beta\eta(\nabla{L}(\bm{\theta}_{t})-\nabla{L}(\bm{\theta}_{t-1}))$, which computes the difference between two consecutive gradients and is referred to as gradient correction [42].
```

> [!notation]
> - $\beta$ — the momentum parameter, a number in $[0,1]$.
> - $\nu_t$ — the auxiliary point of the two-step update at step $t$; the source writes it `v`.

## Remarks

- The source writes the parameters `θ`, the auxiliary point `v` and the objective `L`; the wiki writes $\theta$ and $\mathcal{L}$, and the quote keeps the source's letters. The auxiliary point is written $\nu$ here so that it is not the velocity of [[Stochastic gradient descent with momentum]].
- At $\beta = 0$ the update is [[Gradient descent (definition)|gradient descent]]. With the gradient correction removed it is the [[Heavy Ball update|heavy ball update]]; the correction is what makes NAG look ahead along the momentum.
- [[liu2022provable]] prove a convergence rate for this update on an over-parameterized two-layer network; the update itself is Nesterov's method with a constant momentum parameter, as the source states.
