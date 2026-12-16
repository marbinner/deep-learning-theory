---
type: definition
kind: quantity
aliases: [Escaping efficiency]
summary: "The expected increase in the training objective after a short time when a continuous-time noisy gradient descent starts at a minimum."
source: "[[zhu2019anisotropic]]"
locator: "Section 3.1, Definition 1"
uses: ["[[Standard Brownian motion]]"]
review: draft
---

For a minimum $\theta_0$ of the training objective $\mathcal{L}$, consider the continuous-time gradient descent dynamics with unbiased noise,

$$\mathrm{d}\theta_t = -\nabla_\theta \mathcal{L}(\theta_t)\,\mathrm{d}t + G_t^{1/2}\,\mathrm{d}Z_t,$$

where $G_t$ is a positive semi-definite diffusion covariance matrix and $Z_t$ is a [[Standard Brownian motion|standard Brownian motion]] in $\mathbb{R}^p$. For a fixed time $t$ small enough that $\mathcal{L}(\theta_t)-\mathcal{L}(\theta_0)\ge 0$, the **escaping efficiency** of the minimum is

$$\mathbb{E}_{\theta_t}\bigl[\mathcal{L}(\theta_t)-\mathcal{L}(\theta_0)\bigr],$$

the expected increase of the objective caused by the noise.

```quote
We define the escaping efficiency as the expected increase of the potential or the loss.

#### Definition 1 (Escaping efficiency) .

Suppose we start the dynamics of Eq. (9) from the minimum $\theta_{0}$, then for a fixed time $t$ small enough (such that $L(\theta_{t})-L(\theta_{0})\geq 0$), we call

$$\mathbb{E}_{\theta_{t}}[L(\theta_{t})-L(\theta_{0})]$$

(10)

the escaping efficiency.
```

> [!notation]
> - $G_t$ — the diffusion covariance matrix at time $t$: the source's `$\Sigma_t$` after the learning rate has been absorbed into the noise.

## Remarks

- The source absorbs the learning rate into the covariance before writing its Eq. (9); for [[Stochastic gradient descent (definition)|stochastic gradient descent]] the matrix plays the role of the learning rate times the gradient noise covariance.
- Because the loss difference is non-negative for the small times considered, Markov's inequality bounds the probability that the loss rises by at least a threshold by the escaping efficiency divided by that threshold (the remark after Definition 1).
- The quantity measures the initial tendency to leave a minimum; it is not itself the escape time from the basin.
