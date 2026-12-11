---
type: definition
kind: procedure
family: optimizer
summary: "AdamW with a second, slow exponential moving average of the gradient added to the fast one before the adaptive step."
axis: algorithm
source: "[[pagliardini2024ademamix]]"
locator: "Section 3, the equation labelled AdEMAMix, and Algorithm 1"
variant-of: "[[AdamW]]"
order: first
adaptive: yes
momentum: moving-average
decoupled-weight-decay: yes
state-per-parameter: 3
update-geometry: preconditioned
review: draft
---

**AdEMAMix** is [[AdamW]] with a second exponential moving average of the gradient, one that decays more slowly than the first, added to the bias-corrected first average before the division by the second moment. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], $\mu_t$ and $\nu_t$ the running averages of the gradient and of its entrywise square as in [[Adam]], and decay rates $\beta_1, \beta_2, \beta_3 \in [0, 1)$, it starts from $\mu_0 = \omega_0 = \nu_0 = 0$ and iterates

$$\mu_t = \beta_1 \mu_{t-1} + (1 - \beta_1) \, g_t, \qquad \omega_t = \beta_3 \omega_{t-1} + (1 - \beta_3) \, g_t, \qquad \nu_t = \beta_2 \nu_{t-1} + (1 - \beta_2) \, g_t^2,$$

$$\theta_t = \theta_{t-1} - \eta \left( \frac{\mu_t / (1 - \beta_1^t) + \alpha \, \omega_t}{\sqrt{\nu_t / (1 - \beta_2^t)} + \xi} + \lambda \, \theta_{t-1} \right),$$

where the square, the square root and the division act on each coordinate, $\alpha$ is the weight of the slow average, and only the first average and the second moment are corrected for the bias of their start at zero.

> [!notation]
> - $\omega_t$ — the slow running average of the gradient.
> - $\beta_3$ — the decay rate of the slow running average of the gradient.
> - $\alpha$ — the weight of the slow average in the step.

```quote
AdEMAMix. To keep a high sensitivity to recent gradients, while also incorporating information from older gradients, we add a second EMA (changes compared to AdamW are in Blue):

$\displaystyle\begin{cases}{\bm{m}}_{1}^{(t)}=\beta_{1}{\bm{m}}_{1}^{(t-1)}+(1-\beta_{1}){\bm{g}}^{(t)},\quad\quad\hat{{\bm{m}}}_{1}^{(t)}=\frac{{\bm{m}}_{1}^{(t)}}{1-\beta_{1}^{t}}\\
{\color[rgb]{0,0,1}{\bm{m}}_{2}^{(t)}}{\color[rgb]{0,0,1}=\beta_{3}{\bm{m}}_{2}^{(t-1)}+(1-\beta_{3}){\bm{g}}^{(t)}}\\
{\bm{\nu}}^{(t)}=\beta_{2}{\bm{\nu}}^{(t-1)}+(1-\beta_{2}){{\bm{g}}^{(t)}}^{2},\quad\quad\hat{{\bm{\nu}}}^{(t)}=\frac{{\bm{\nu}}^{(t)}}{1-\beta_{2}^{t}}\\
{\bm{\theta}}^{(t)}={\bm{\theta}}^{(t-1)}-\eta\big(\frac{\hat{{\bm{m}}}_{1}^{(t)}{\color[rgb]{0,0,1}+\alpha{\bm{m}}_{2}^{(t)}}}{\sqrt{\hat{{\bm{\nu}}}^{(t)}}+{\epsilon}}+\lambda{\bm{\theta}}^{(t-1)}\big).\end{cases}$

(AdEMAMix)

In our experiments, while the values of $\beta_{1},\beta_{2}$ remain similar to those of equation AdamW, we often use $\beta_{3}=0.9999$. We find $\alpha\in[4,10]$ to work well in practice.
```

## Remarks

- The source writes the two averages as `m_1` and `m_2`, the second moment as `ν`, the weight of the slow average as `α`, its decay rate as `β_3` and the constant in the denominator as `ε`. Its `α` is not a learning rate; the learning rate is $\eta$.
- The slow average is not corrected for the bias of its start at zero; the source notes that leaving it uncorrected lets the momentum buffer fill itself slowly, and that models with a large $\beta_3$ diverged early despite this.
- The full algorithm raises the weight and the decay rate of the slow average from small values over training: $\alpha$ linearly, reaching its final value after a fixed number of steps, which the source typically sets to the total number of iterations, and $\beta_3$ along a curve chosen so that the number of past steps carrying half the weight grows linearly (Appendix A.1). The iteration above has both at their final values. The source reports that the schedulers are not needed when AdEMAMix is switched on in the middle of training.
- The source reports $\beta_3 = 0.9999$ and $\alpha \in [4, 10]$ to work well in its experiments. Setting $\beta_1 = 0$ replaces the first average by the gradient itself, which brings the memory cost down to that of [[AdamW]] at the cost of potentially less stable training.
- The optimizer keeps three tensors of the size of the parameters, $\mu_t$, $\omega_t$ and $\nu_t$; with $\beta_1 = 0$ it keeps two.
- The decay term is the one of the source's AdamW equation: it is added to the adaptive step and scaled by the learning rate with it, rather than added to the gradient.
