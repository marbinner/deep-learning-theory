---
type: assumption
summary: "Training runs normalized momentum mirror descent: each gradient is divided by its dual norm, averaged with an exponential moving average with momentum parameter beta, and the step is taken in the mirror coordinates of that average."
axis: algorithm
source: "[[yang2026implicit]]"
locator: "Eq. (5)"
review: draft
---

Training runs **normalized momentum mirror descent** (NMMD) with respect to a smoothed mirror potential $\psi$: with $v_t$ the gradient of the training loss at step $t$ divided by its dual norm $\lVert \cdot \rVert_{\psi,\star}$, and $\theta_t$ the mirror coordinate $\nabla \psi(w_t)$, the iterates are

$$s_t = \beta \, s_{t-1} + (1 - \beta) \, v_t , \qquad \theta_{t+1} = \theta_t - \eta_t \, s_t , \qquad s_{-1} = 0 ,$$

with a step size $\eta_t > 0$ and a momentum parameter $\beta \in [0, 1)$. At $\beta = 0$ the update is [[Mirror descent|mirror descent]] on the normalized gradient. The source writes the normalized gradient as `b(w)`, the running average as `m_t`, the mirror coordinate as `\theta_t` and the weights as `w_t`; this note writes them $v_t$ and $s_t$, because the wiki reserves $b$ for a bias and $m$ for a width.

```quote
We consider normalized momentum mirror descent (NMMD) with the updates

$\displaystyle m_{t}=\beta m_{t-1}+(1-\beta)b(w_{t}),$

(5)

$\displaystyle\theta_{t+1}=\theta_{t}-\eta_{t}m_{t},$

$\displaystyle\theta_{t}:=\nabla\psi(w_{t}),$

where $m_{-1}=0$, $\eta_{t}>0$ is the stepsize, and
$\beta\in[0,1)$ is the momentum parameter.
```

> [!notation]
> - $v_t$ — the normalized gradient at step $t$: the gradient of the training loss at $w_t$ divided by its dual norm.
> - $s_t$ — the exponential moving average of the normalized gradients up to step $t$.
> - $\beta$ — the momentum parameter of the exponential moving average, a number in $[0, 1)$.
> - $\psi$ — the smoothed mirror potential of [[Absolutely homogeneous smoothed mirror potential]], whose gradient gives the mirror coordinate.

## Remarks

- Normalization comes before momentum: each gradient is divided by its exact dual norm and the average is taken of the normalized gradients. The reverse order, momentum first and normalization of the average after it, is the variant that the source analyses in its Appendix E and that normalized momentum steepest descent, including Muon, follows; the two agree at $\beta = 0$ and need not generate the same trajectory for $\beta > 0$.
- The potential is the smoothed one of [[Absolutely homogeneous smoothed mirror potential]], so that $\nabla \psi$ is invertible everywhere; the source states the update for that potential.
- The dual norm of the step and the margin are those of the geometry the potential induces; [[Mirror descent]] states the unnormalized update and does not fix a potential's homogeneity.
