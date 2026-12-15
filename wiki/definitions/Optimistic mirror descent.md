---
type: definition
kind: procedure
summary: A gradient-based update for a zero-sum game that adds one step of the previous gradient as a prediction of the next one, in place of the current gradient alone.
axis: algorithm
source: "[[daskalakis2018training]]"
locator: "Section 2.1, Equations (5) and (8)"
review: draft
---

**Optimistic mirror descent** (OMD) is a training procedure for a zero-sum game in which each player updates using the current gradient plus the change of a predicted next gradient relative to the previous prediction. For a game with minimizing player's parameters $s$ and maximizing player's parameters $r$, a learning rate $\eta>0$, and predictors $M_{r,t+1}$ and $M_{s,t+1}$ of the next gradients, the updates are

$$\begin{aligned}
r_{t+1} &= r_t + \eta\bigl(\nabla_r \mathcal{L}(s_t,r_t) + M_{r,t+1} - M_{r,t}\bigr),\\
s_{t+1} &= s_t - \eta\bigl(\nabla_s \mathcal{L}(s_t,r_t) + M_{s,t+1} - M_{s,t}\bigr).
\end{aligned}$$

When the predictor is the previous iteration's gradient, $M_{r,t+1}=\nabla_r\mathcal{L}(s_t,r_t)$ and $M_{s,t+1}=\nabla_s\mathcal{L}(s_t,r_t)$, this is the two-step update the source uses in its theory:

$$\begin{aligned}
r_{t+1} &= r_t + 2\eta\nabla_r\mathcal{L}(s_t,r_t) - \eta\nabla_r\mathcal{L}(s_{t-1},r_{t-1}),\\
s_{t+1} &= s_t - 2\eta\nabla_s\mathcal{L}(s_t,r_t) + \eta\nabla_s\mathcal{L}(s_{t-1},r_{t-1}).
\end{aligned}$$

```quote
In the case where the predictor is simply the last iteration gradient, then the update rule for OMD boils down to the following simple form:

$\displaystyle w_{t+1}=$
$\displaystyle w_{t}+2\eta\cdot\nabla_{w,t}-\eta\cdot\nabla_{w,t-1}$

(5)

$\displaystyle\theta_{t+1}=$
$\displaystyle\theta_{t}-2\eta\cdot\nabla_{\theta.t}+\eta\cdot\nabla_{\theta,t-1}$

[...]

For an arbitrary set of predictors, the latter boils down to the following set of update rules:

$\displaystyle w_{t+1}=$
$\displaystyle w_{t}+\eta\cdot\left(\nabla_{w,t}+M_{w,t+1}-M_{w,t}\right)$

(8)

$\displaystyle\theta_{t+1}=$
$\displaystyle\theta_{t}-\eta\cdot\left(\nabla_{\theta,t}+M_{\theta,t+1}-M_{\theta,t}\right)$
```

> [!notation]
> - $s$ — the minimizing player's parameters; the source writes them `\theta`.
> - $r$ — the maximizing player's parameters; the source writes them `w`.
> - $M$ — a predicted next gradient for one of the players; the source writes it `M_{\theta,t+1}` or `M_{w,t+1}`.

## Remarks

- The source writes the generator's parameters as `\theta`, the discriminator's as `w`, and the gradients as `\nabla_{\theta,t}` and `\nabla_{w,t}`; this note writes $s,r$ and spells the gradients out.
- In the source, the first player is the generator minimizing and the second the discriminator maximizing the WGAN loss; each player's update adds that player's own predicted next gradient relative to its previous prediction, with the sign of the player's ascent or descent as shown.
- The algorithm is optimistic in that it uses the last observed gradient as a prediction of the next one; the source also defines stochastic and optimistic-Adam variants for experiments.
