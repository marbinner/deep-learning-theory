---
type: definition
kind: procedure
family: optimizer
summary: Adam with the exponential moving average of the squared deviation of the gradient from that average in place of the average of its square.
axis: algorithm
source: "[[zhuang2020adabelief]]"
locator: "Algorithm 2 and Section 2.1"
order: first
adaptive: yes
momentum: moving-average
decoupled-weight-decay: no
state-per-parameter: 2
update-geometry: preconditioned
variant-of: "[[Adam]]"
review: draft
---

**AdaBelief** is [[Adam]] with the second moment of [[Adam]] replaced by the variance of the gradient around its own moving average. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], $\mu_t$ the running average of the gradient and $\beta_1, \beta_2 \in [0, 1)$ the decay rates of the two averages as in [[Adam]], it starts from $\mu_0 = s_0 = 0$ and iterates

$$\mu_t = \beta_1 \mu_{t-1} + (1 - \beta_1) \, g_t, \qquad s_t = \beta_2 s_{t-1} + (1 - \beta_2) \, (g_t - \mu_t)^2 + \xi,$$

$$\theta_t = \theta_{t-1} - \eta \, \frac{\mu_t / (1 - \beta_1^t)}{\sqrt{s_t / (1 - \beta_2^t)} + \xi} ,$$

where the square, the square root and the division act on each coordinate, the powers in the two bias corrections are the $t$-th powers of $\beta_1$ and $\beta_2$, and $\xi > 0$ is a small constant, which the source adds inside the average $s_t$ and again in the denominator. Only the first average and $s_t$ are corrected for the bias of their start at zero.

> [!notation]
> - $s_t$ — the running average of the entrywise squared deviation of the gradient from the running average of the gradient.

```quote
Adam and AdaBelief are summarized in Algo. 1 and Algo. 2, where all operations are element-wise, with differences marked in blue. Note that no extra parameters are introduced in AdaBelief. Specifically, in Adam, the update direction is $m_{t}/\sqrt{v_{t}}$, where $v_{t}$ is the EMA of $g_{t}^{2}$; in AdaBelief, the update direction is $m_{t}/\sqrt{s_{t}}$, where $s_{t}$ is the EMA of $(g_{t}-m_{t})^{2}$. [...] Note that an extra $\epsilon$ is added to $s_{t}$ during bias-correction, in order to better match the assumption that $s_{t}$ is bouded below (the lower bound is at leat $\epsilon$).
```

## Remarks

- The source writes the learning rate as `α`, the two averages as `m_t` and `s_t`, and the constant as `ε`; this note writes the learning rate as $\eta$ and the constant as $\xi$, as [[Adam]] does.
- The source places `ε` differently in its two statements of the algorithm: inside the update of $s_t$ in Algorithm 2 of Section 2.1, and outside it in Algorithm 3 of the appendix. This note follows Algorithm 2.
- The update keeps the same two tensors of the size of the parameters as [[Adam]], the first average $\mu_t$ and the average $s_t$, and introduces no parameter that [[Adam]] does not have.
- The convergence analysis of the source (Theorems 2.1 and 2.2) is stated without the bias correction and assumes the coordinates of $s_t$ are non-decreasing; to have this in code the source says the update takes the element-wise maximum of $s_t$ and $s_{t-1}$, and Appendix A gives this maximum as an optional AMSGrad-style branch of the algorithm. The update written above has no such maximum.
- Decoupled weight decay is not part of the algorithm as the source defines it: the ImageNet experiment of the source adds it to AdaBelief as an experiment setting, following the decoupled decay of [[loshchilov2019decoupled]], and does not make it part of the optimizer.
