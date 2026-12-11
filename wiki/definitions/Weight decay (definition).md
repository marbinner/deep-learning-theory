---
type: definition
kind: procedure
family: regularizer
summary: An update that shrinks the parameters by a constant factor at every step, applied to them directly and not through the gradient of the loss.
axis: algorithm
source: "[[zhang2019three]]"
locator: "Section 3, the update rule before Eq. (6)"
review: draft
---

**Weight decay** shrinks the parameters by a constant factor at every step, and the step on the loss is added to the shrunken parameters. With $\eta$ the learning rate, $\lambda$ the strength of the decay, $\theta$ the parameters and $g_t$ the stochastic gradient of the loss at step $t$, [[Stochastic gradient descent (definition)|stochastic gradient descent]] with weight decay iterates

$$\theta_t = (1 - \eta\lambda)\,\theta_{t-1} - \eta\,g_t .$$

The shrink acts on $\theta_{t-1}$ directly and does not pass through the gradient. With an optimizer whose step on the loss alone is $u_t$, the update is

$$\theta_t = (1 - \eta\lambda)\,\theta_{t-1} - \eta\,u_t ,$$

which is how the decay is applied in Adam with decoupled weight decay, AdamW.

```quote
Gradient descent with weight decay is defined by the following update rule:
${\bm{\theta}}^{t+1}\leftarrow(1-\eta\beta){\bm{\theta}}^{t}-\eta\nabla\mathcal{L}({\bm{\theta}}^{t})$,
where $\beta$ defines the rate of the weight decay per step and $\eta$ is the learning rate.
```

> [!notation]
> - $u_t$ — the step that the optimizer takes on the loss alone at step $t$, before the decay.

## Remarks

- The source writes the strength of the decay as `β`; this note writes $\lambda$, the wiki's symbol for the strength of a penalty. The per-step factor is one minus the learning rate times it, in both.
- Loshchilov & Hutter write the same update as $\theta_{t+1} = (1-\lambda)\theta_t - \eta\nabla f_t(\theta_t)$ (their Equation 1), with the learning rate absorbed into the decay coefficient. This note keeps the learning rate in the factor, as the source of the quote does.
- With plain stochastic gradient descent, weight decay gives the same iterates as [[L2 regularization (definition)|L2 regularization]]; with an optimizer that rescales the gradient coordinate by coordinate it does not, and no penalty coefficient repairs the difference.
- Applied after the step rather than before it, the same factor is the decoupled decay of AdamW and of SGD with momentum in [[loshchilov2019decoupled]].
