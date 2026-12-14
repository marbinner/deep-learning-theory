---
type: assumption
aliases: [Mean-field gradient flow]
summary: The parameters follow gradient flow on the training loss with the learning rate scaled by the width times the square of the feature-learning strength.
axis: algorithm
source: "[[bordelon2023dynamics]]"
locator: "Section 2, Eq. (1)"
review: draft
---

The parameters $\theta$ of a network in the [[Mean-field parameterization at fixed feature-learning strength|mean-field parameterization]] follow gradient flow on the training loss,

$$\frac{\mathrm{d}\theta_t}{\mathrm{d}t} = -m\,\gamma^2\,\nabla_\theta \mathcal{L}(\theta_t),$$

with $m$ the width and $\gamma$ the feature-learning strength; the source says the scaling makes the rate of change of the output of order one and the rate of change of a hidden pre-activation of order $\gamma$ at initialization, and that it covers gradient descent as well as gradient flow. The loss is computed over the training dataset.

> [!notation]
> - $\gamma$ — the feature-learning strength of the [[Mean-field parameterization at fixed feature-learning strength|mean-field parameterization]]: the output is divided by it and by the width, and the learning rate above is scaled by its square.

```quote
The parameters $\bm{\theta}=\{\bm{W}^{0},\bm{W}^{1},...,\bm{w}^{L}\}$ are optimized with gradient descent or gradient flow $\frac{d}{dt}\bm{\theta}=-N\gamma^{2}\nabla_{\bm{\theta}}\mathcal{L}$ where $\mathcal{L}=\mathbb{E}_{\bm{x}_{\mu}\in\mathcal{D}}\ \ell(f(\bm{x}_{\mu},\bm{\theta}),y_{\mu})$ is a loss computed over dataset $\mathcal{D}=\{(\bm{x}_{1},y_{1}),(\bm{x}_{2},y_{2}),\ldots(\bm{x}_{P},y_{P})\}$.
```

## Remarks

- The learning rate is the one that keeps the dynamics of order one as the width grows at fixed $\gamma$: it is $m$ times the square of [[Gradient flow (definition)|gradient flow]]'s unit learning rate.
- The source writes the width as `N`; this wiki writes it $m$.