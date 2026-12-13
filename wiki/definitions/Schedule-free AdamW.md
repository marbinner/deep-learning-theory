---
type: definition
kind: procedure
family: optimizer
summary: "AdamW wrapped in schedule-free training: the weight-decayed AdamW step is taken on a base sequence, and the iterate that is returned is a weighted average of that sequence, with gradients evaluated at a point interpolated between the two."
axis: algorithm
source: "[[defazio2024road]]"
locator: "Algorithm 1"
variant-of: "[[AdamW]]"
order: first
adaptive: yes
decoupled-weight-decay: yes
state-per-parameter: 2
update-geometry: preconditioned
review: draft
---

**Schedule-free AdamW** is [[AdamW]] run under [[Schedule-free optimization]]: the weight-decayed AdamW step is taken on a base sequence $z_t$, and the iterate that is returned, the source's current best estimate of the parameters, is a running average $\theta_t$ of that sequence, with each stochastic gradient evaluated at a point $a_t$ that interpolates between the two. With $g_t$ the stochastic gradient at $a_t$, $\eta_t$ the learning rate at step $t$, $\beta \in [0, 1]$ the momentum parameter, $c_{t+1} = \eta_t^2 / \sum_{i=1}^{t} \eta_i^2$ the weight of the base sequence at step $t+1$ in the average, and $\nu_t$ the running average of the entrywise square of the gradient as in [[Adam]], it starts from $z_1 = \theta_1$ and $\nu_0 = 0$ and iterates

$$a_t = (1 - \beta) \, z_t + \beta \, \theta_t, \qquad z_{t+1} = z_t - \eta_t \, \frac{g_t}{\sqrt{\nu_t} + \xi} - \eta_t \, \lambda \, a_t, \qquad \theta_{t+1} = (1 - c_{t+1}) \, \theta_t + c_{t+1} \, z_{t+1},$$

where the square, the square root and the division act on each coordinate, $\eta_t$ carries a warmup and the bias correction of the second moment, $\nu_t = \beta_2 \, \nu_{t-1} + (1 - \beta_2) \, g_t^2$, and the weight decay is applied at the gradient location $a_t$: as in [[AdamW]], the decay is applied to the parameters outside the adaptive step. The interpolation is the source's alternative form of momentum, which replaces traditional momentum: at $\beta = 1$ the gradient location is the average itself, which is primal averaging, and at $\beta = 0$ it is the base sequence, which is Polyak–Ruppert averaging.

```quote
The $y$ sequence is the gradient location sequence (on which gradients are evaluated at each step) and the $x$ sequence is the evaluation sequence, our current best estimate of the parameters. The $z$ sequence is the base sequence, which is where the base optimizer’s update is performed (in this case SGD). [...] Whereas SGDM tracks the current point $x$ and the momentum buffer $m$, we can track $x$ and $z$. The quantity $y$ can be computed directly from the latest values of $x$ and $z$, and so doesn’t need to be explicitly stored. It’s also possible to instead store $z$ and $y$, and then compute $x$ when needed. This low memory usage is the case for AdamW also, see Algorithm 1.
```

## Remarks

- The source writes the base sequence as `z`, the gradient-location sequence as `y`, the evaluation sequence as `x`, the learning rate as `γ` and its per-step value as `γ_t`, the second moment as `v`, the momentum parameter as `β_1` and its decay rate as `β_2`, and the constant in the denominator as `ε`; here they are $z$, $a$, $\theta$, $\eta$, $\eta_t$, $\nu$, $\beta$ and $\xi$, as [[Schedule-free optimization]] and [[Adam]] do. The source's momentum parameter is its `β_1`, not its `β_2`, which is the decay rate of the second moment.
- The algorithm stores two tensors of the size of the parameters, the base sequence $z_t$ and the second moment $\nu_t$; the gradient location is computed from the latest values of the base and evaluation sequences and is never stored, so the memory is that of [[AdamW]] itself (Section 4.4).
- The weight decay is applied at the gradient location $a_t$ rather than at the base sequence, which the source reports as significantly better on some problems including ImageNet and NanoGPT training, and reads the decay there as the use of an additional L2-regularizer term in the loss (Section 4.4).
- The learning rate carries a linear warmup over a fixed number of steps and the bias correction of the second moment, $\eta_t = \eta \sqrt{1 - \beta_2^{t}} \min(1, t/W_{\mathrm{warmup}})$, where the source writes the number of warmup steps as `T_warmup`, which approaches $\eta$ once the warmup and the bias-correction period end; the source reports that a warmup over a fixed duration is still necessary for the method (Section 4.4).
- The momentum property of the entry is left out: the interpolation is none of the catalogue's four forms. The source calls it an alternative form of momentum that replaces traditional momentum; at $\beta = 1$ the gradient location is the average itself, which is primal averaging, and at $\beta = 0$ it is the base sequence, which is Polyak–Ruppert averaging (Section 1.1, Section 2).
- The source reports that Schedule-free AdamW was the core algorithm of its winning entry to the MLCommons 2024 AlgoPerf Algorithmic Efficiency Challenge Self-Tuning track (Abstract; Section 4.2).
