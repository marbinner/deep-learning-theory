---
type: definition
kind: procedure
family: optimizer
summary: Adam with the weight decay applied to the parameters directly, outside the adaptive step, rather than added to the gradient.
axis: algorithm
source: "[[loshchilov2019decoupled]]"
locator: "Algorithm 2 and Section 2"
review: draft
---

**AdamW** is [[Adam]] with the weight decay applied to the parameters directly, outside the adaptive step, rather than as a penalty added to the loss. With $g_t$ the stochastic gradient of the loss at step $t$, and $\mu_t$ and $\nu_t$ the running averages of the gradient and of its entrywise square as in [[Adam]], the update is

$$\theta_t = \theta_{t-1} - \eta \, \frac{\hat\mu_t}{\sqrt{\hat\nu_t} + \xi} - \lambda \, \theta_{t-1},$$

where $\hat\mu_t = \mu_t / (1 - \beta_1^t)$ and $\hat\nu_t = \nu_t / (1 - \beta_2^t)$ are the bias-corrected averages, and the square, the square root and the division act on each coordinate. The first term is the adaptive step of [[Adam]] and the second is the decay, applied with its own coefficient and not rescaled by the learning rate or by the second moment.

```quote
We decouple weight decay and loss-based gradient updates in Adam as shown in line 12 of Algorithm 2; this gives rise to our variant of Adam with decoupled weight decay (AdamW).
```

## Remarks

- The source writes the base learning rate as `α` and multiplies it by a schedule multiplier `η_t` that can be fixed, decayed, or used for warm restarts; the formula here takes the multiplier to be one and writes the base learning rate as $\eta$.
- The source shows the variant for stochastic gradient descent with momentum as well, calling it SGDW; this note is only about Adam.
- The difference from adding a penalty to the loss is not cosmetic: for an adaptive method, the gradient of the penalty is rescaled by the second moment along with the gradient of the loss, so no penalty gives the same iterates as decoupled decay (Proposition 2 of the source).
