---
type: definition
kind: procedure
family: optimizer
summary: Adam with the update of each layer rescaled so that its norm is of the same order as that layer's parameters, for large-batch training.
axis: algorithm
source: "[[you2020large]]"
locator: "Algorithm 2 and Section 3.2"
variant-of: "[[Adam]]"
order: first
adaptive: yes
momentum: moving-average
decoupled-weight-decay: no
state-per-parameter: 2
update-geometry: preconditioned
review: draft
---

**LAMB** (the source calls it a layerwise adaptive large batch optimization technique) is [[Adam]] with the update of each layer rescaled before it is applied, so that the norm of a layer's step is of the same order as the norm of that layer's parameters. With $g_t$ the stochastic gradient at step $t$, $\mu_t$ and $\nu_t$ the running averages of the gradient and of its entrywise square as in [[Adam]], decay rates $\beta_1, \beta_2 \in (0, 1)$ and the bias-corrected averages $\hat\mu_t = \mu_t / (1 - \beta_1^t)$ and $\hat\nu_t = \nu_t / (1 - \beta_2^t)$, it starts from $\mu_0 = \nu_0 = 0$ and iterates

$$r_t = \frac{\hat\mu_t}{\sqrt{\hat\nu_t} + \xi}, \qquad \theta^{(l)}_{t+1} = \theta^{(l)}_t - \eta_t \, \frac{\psi\bigl(\lVert \theta^{(l)}_t \rVert\bigr)}{\bigl\lVert r^{(l)}_t + \lambda \, \theta^{(l)}_t \bigr\rVert} \, \bigl( r^{(l)}_t + \lambda \, \theta^{(l)}_t \bigr),$$

for each layer $l$, where the square, the square root and the division in the definition of $r_t$ act on each coordinate, $r^{(l)}_t$ and $\theta^{(l)}_t$ are the parts of $r_t$ and $\theta_t$ in layer $l$, $\xi > 0$ is a small constant, $\lambda \ge 0$ is the weight decay, and $\psi$ is a positive scaling function of the norm of the layer's parameters; in its experiments the source takes $\psi$ to clip its argument to an interval, $\psi(z) = \min\{\max\{z, \gamma_{\mathrm{lo}}\}, \gamma_{\mathrm{hi}}\}$ with $0 < \gamma_{\mathrm{lo}} \le \gamma_{\mathrm{hi}}$.

```quote
Algorithm 2 Lamb

Input: $x_{1}\in\mathbb{R}^{d}$, learning rate $\{\eta_{t}\}_{t=1}^{T}$, parameters $0<\beta_{1},\beta_{2}<1$, scaling function $\phi$, $\epsilon>0$

Set $m_{0}=0$, $v_{0}=0$

for $t=1$ to $T$ do

Draw b samples $S_{t}$ from $\mathbb{P}$.

Compute $g_{t}=\frac{1}{|\mathcal{S}_{t}|}\sum_{s_{t}\in\mathcal{S}_{t}}\nabla\ell(x_{t},s_{t})$.

$m_{t}=\beta_{1}m_{t-1}+(1-\beta_{1})g_{t}$

$v_{t}=\beta_{2}v_{t-1}+(1-\beta_{2})g_{t}^{2}$

$m_{t}=m_{t}/(1-{\beta}_{1}^{t})$

$v_{t}=v_{t}/(1-{\beta}_{2}^{t})$

Compute ratio $r_{t}=\frac{m_{t}}{\sqrt{v_{t}}+\epsilon}$

$x_{t+1}^{(i)}=x_{t}^{(i)}-\eta_{t}\frac{\phi(\|x_{t}^{(i)}\|)}{\|r_{t}^{(i)}+\lambda x_{t}^{(i)}\|}(r_{t}^{(i)}+\lambda x_{t}^{(i)})$

end for
```

> [!notation]
> - $r_t$ — the bias-corrected adaptive update at step $t$, before the layer-wise scaling.
> - $\psi$ — the scaling function applied to the norm of a layer's parameters.
> - $\gamma_{\mathrm{lo}}$ — the lower bound to which the source clips the argument of the scaling function.
> - $\gamma_{\mathrm{hi}}$ — the upper bound to which the source clips it.
> - $z$ — the argument of the scaling function: the norm of a layer's parameters.

## Remarks

- The source calls this layer-wise factor the trust ratio, and reports that the trust ratios of different layers are very different from each other and that the ratio helps the slow learners train faster (Appendix H).
- The source gives as default settings the weight decay rate $\lambda = 0.01$, $\beta_1 = 0.9$, $\beta_2 = 0.999$ and $\xi = 10^{-6}$ (Appendix H).
- The source reports that the bias correction of the two averages, the divisions by $1 - \beta_1^t$ and $1 - \beta_2^t$, has essentially the same effect as a learning-rate warmup, and that it removed them from the optimizer without a drop in test or validation accuracy on BERT and ImageNet (Appendix E).
- With $\beta_1 = 0$ and $\beta_2 = 0$, outside the range $0 < \beta_1, \beta_2 < 1$ that Algorithm 2 states for its input, the update reduces to sign descent with the learning rate scaled by the square root of the layer's dimension (Section 3.2).
- The weight decay enters as $\lambda \theta_t$ inside the same expression that is rescaled, not as a decay applied to the parameters apart from the gradient step, which is why the entry records no decoupled weight decay.
- The source writes the parameters as `x`, the number of layers as `h`, the index of a layer as `i`, the scaling function as `\phi`, the constant in the denominator as `\epsilon`, and the bias-corrected averages as the reassigned `m_t` and `v_t`; this note writes the parameters as $\theta$, the layer as $l$, the scaling function as $\psi$, the constant as $\xi$, and the bias-corrected averages as $\hat\mu_t$ and $\hat\nu_t$.
