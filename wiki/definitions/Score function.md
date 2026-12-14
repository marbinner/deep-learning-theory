---
type: definition
kind: object
summary: The score function of a density is the gradient of its log-density with respect to the input, and the score of a model does not depend on its normalizing constant.
source: "[[song2020sliced]]"
locator: "Section 2"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **score function** of a probability density on $\mathbb{R}^d$ is the gradient of its logarithm with respect to the input. The score of the density $\rho$ of the data is

$$r(x) := \nabla_x \log \rho(x),$$

and the score of a model density $q_\theta$, known only up to a normalizing constant $Z(\theta)$, is

$$r_\theta(x) := \nabla_x \log q_\theta(x),$$

which does not depend on $Z(\theta)$.

```quote
For convenience, we denote the score functions of $p_{m}$ and $p_{d}$ as $\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})\triangleq\nabla_{\mathbf{x}}\log p_{m}(\mathbf{x};{\boldsymbol{\theta}})$ and $\mathbf{s}_{d}(\mathbf{x})\triangleq\nabla_{\mathbf{x}}\log p_{d}(\mathbf{x})$ respectively. Note that since $\log p_{m}(\mathbf{x};{\boldsymbol{\theta}})=\log\tilde{p}_{m}(\mathbf{x};{\boldsymbol{\theta}})-\log Z_{\boldsymbol{\theta}}$, we immediately conclude that $\mathbf{s}_{m}(\mathbf{x};{\boldsymbol{\theta}})$ does not depend on the intractable partition function $Z_{\boldsymbol{\theta}}$.
```

> [!notation]
> - $r$ — a score function, the gradient of the log-density of a distribution; the score of the data density is $r(x)$, and the score of the model with parameters $\theta$ is $r_\theta(x)$.
> - $\rho(x)$ — the density of the data distribution.
> - $q_\theta(x)$ — the density of the model with parameters $\theta$, known up to its normalizing constant.
> - $Z(\theta)$ — the normalizing constant of the model.

## Remarks

- The source writes `s_m` for the score of the model and `s_d` for the score of the data, `p_m` for the normalized model density and `p̃_m` for the unnormalized one; this note writes $r_\theta$, $r$, $q_\theta$ and the unnormalized density whose logarithm has the same gradient.
- The source writes `D` for the input dimension, which this wiki writes $d$.