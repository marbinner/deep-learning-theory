---
type: definition
kind: procedure
family: optimizer
summary: A first-order optimizer found by program search that keeps one momentum, takes the sign of an interpolation of the momentum with the current gradient as its update, and applies decoupled weight decay.
axis: algorithm
source: "[[chen2023symbolic]]"
locator: "Algorithm 2"
order: first
adaptive: no
momentum: moving-average
decoupled-weight-decay: yes
state-per-parameter: 1
update-geometry: sign
review: draft
---

**Lion**, short for EvoLved Sign Momentum, is the optimizer that [[chen2023symbolic]] discovered by program search and simplified to three steps per parameter. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], it keeps one momentum $m_t$, starting from $m_0 = 0$, and iterates

$$z_t = \rho_1 \, m_{t-1} + (1 - \rho_1) \, g_t, \qquad \theta_t = \theta_{t-1} - \eta \left( \operatorname{sign}(z_t) + \lambda \, \theta_{t-1} \right), \qquad m_t = \rho_2 \, m_{t-1} + (1 - \rho_2) \, g_t,$$

where $\rho_1$ and $\rho_2$ are two decay rates, $\eta$ is the learning rate, $\lambda$ is the strength of the decoupled weight decay, and the sign acts on each coordinate, so that the step has the same magnitude $\eta$ in every coordinate. The momentum that the step uses is an interpolation of the stored momentum with the current gradient; the momentum that the next step uses is a slower average of the gradients. Unlike [[Adam]] and [[AdamW]], it keeps no second moment, and unlike [[Sign descent (definition)|sign descent]] the sign is taken of an average of gradients, not of the gradient itself. The source's default rates, found by the search, are $\rho_1 = 0.9$ and $\rho_2 = 0.99$.

> [!notation]
> - $z_t$ — the interpolation of the momentum with the current gradient whose sign is the update.
> - $\rho_1$ — the decay rate of the interpolation that forms the update.
> - $\rho_2$ — the decay rate of the moving average of the gradients that is stored as the momentum.

```quote
Our method discovers a simple and effective optimization algorithm, Lion (EvoLved Sign Momentum). It is more memory-efficient than Adam as it only keeps track of the momentum. Different from adaptive optimizers, its update has the same magnitude for each parameter calculated through the sign operation. [...] $c_{t}\leftarrow\beta_{1}m_{t-1}+(1-\beta_{1})g_{t}$ [...] $\theta_{t}\leftarrow\theta_{t-1}-\eta_{t}(\text{sign}(c_{t})+\lambda\theta_{t-1})$ [...] $m_{t}\leftarrow\beta_{2}m_{t-1}+(1-\beta_{2})g_{t}$
```

## Remarks

- The source writes the momentum as `m_t`, its interpolation as `c_t`, the two decay rates as `\beta_{1}` and `\beta_{2}`, the decay strength as `\lambda` and the learning rate as `\eta_{t}`; this note writes the two rates as $\rho_1$ and $\rho_2$, because $\beta_1$ and $\beta_2$ already have the meanings they have in [[Adam]], the interpolation as $z_t$, because [[Adafactor]] writes `c_t` for the running average of the column sums of the squared gradient, and the learning rate as $\eta$, taking it constant as the notes of [[Adam]] and [[AdamW]] do. The pseudocode of Algorithm 2 lets $\eta$ change with the step. The momentum keeps the source's `m_t`: the wiki's $m$ is the width of a network, and this note does not give $m$ another meaning, so the momentum is the symbol $m$ with the index $t$.
- The order of the three steps matters: the update is taken before the momentum is updated with the current gradient, so the step uses the momentum up to step $t-1$ interpolated with $g_t$, and the momentum stored after the step has decayed from $m_{t-1}$, not from $m_t$.
- The bias correction that [[Adam]] applies to its averages is not needed: the source notes that it does not change the direction of the update (Section 3.1).
- The two decay rates play different roles: $\rho_2 = 0.99$ lets the momentum remember a longer history of the gradients, while the interpolation with $\rho_1 = 0.9$ puts more weight on the current gradient before the sign is taken (Section 3.2). An ablation with one moving average and the sign of it performs worse than five adaptive baselines on ImageNet (Section 4.6).
- Because the update is $\pm 1$ in every coordinate (the source compares it with the weight-decay term omitted), its norm usually is larger than those produced by SGD and adaptive algorithms; the source reports that a suitable learning rate for Lion is typically 3-10x smaller than that of AdamW, and that $\lambda$ is then 3-10x larger to keep the effective weight decay $\eta \lambda$ at a similar strength (Section 5).
- The update is a sign step as in [[Sign descent (definition)]], but on the interpolated momentum; the source notes that the closest handcrafted optimizer, signSGD and its momentum variant, has a different momentum update rule (Section 3.2).
- The source writes Lion as found; whether its iterates converge, and how fast, it does not study. Its experiments report that the advantage over AdamW grows with the batch size, that the advantage is small on ResNet image classification and under strong augmentations, and that on several massive, high-quality datasets Lion performs similarly to AdamW (Sections 4.6 and 6).