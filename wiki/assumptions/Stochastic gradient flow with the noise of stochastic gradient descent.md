---
type: assumption
summary: The training is stochastic gradient flow whose diffusion is matched to the covariance of the noise of mini-batch stochastic gradient descent, so the noise lives in the span of the inputs and vanishes at a global minimum.
axis: algorithm
source: "[[pesme2021sgd]]"
locator: "Section 2.2, Eq. (3)"
review: draft
---

The source states this condition on an overparametrised noiseless regression problem: there are more parameters than samples, $n < d$, and some parameter vector reproduces the labels exactly, so the training loss can reach zero. The noise the equation is built from is the residual of that vector on the sampled examples, centred, and its scale is proportional to that residual, so it vanishes at an exact fit. The two halves of the parameters then follow the stochastic differential equation

$$\mathrm{d}w_{t,+} = -\nabla_{w_+} \mathcal{L}(w_t)\,\mathrm{d}t + 2\sqrt{\gamma/n}\,\sqrt{\mathcal{L}(w_t)}\; w_{t,+} \odot [X^\top \mathrm{d}g_t], \qquad \mathrm{d}w_{t,-} = -\nabla_{w_-} \mathcal{L}(w_t)\,\mathrm{d}t - 2\sqrt{\gamma/n}\,\sqrt{\mathcal{L}(w_t)}\; w_{t,-} \odot [X^\top \mathrm{d}g_t],$$

where $\mathcal{L}$ is the training loss, $\gamma > 0$ the step size, $X$ the $n \times d$ matrix of training inputs, $\odot$ the entrywise product, and $g_t$ a standard Brownian motion in $\mathbb{R}^n$. The diffusion term is chosen so that the Euler discretization of the equation with step size $\gamma$ is a Markov chain whose covariance matches that of mini-batch stochastic gradient descent: the noise lies in the span of the inputs and its scale is proportional to the square root of the loss, so it vanishes at a global minimum of the training loss.

```quote
Guided by the previous considerations, we study the following stochastic gradient flow: [...] where $\mathop{}\!\mathrm{d}B_{t}$ is a standard $\mathbb{R}^{n}$ Brownian motion. The SDE is a perturbed gradient flow with a diffusion term that is defined such that its Euler discretisation with step size $\gamma$ leads to a Markov Chain whose covariance exactly matches SGD's noise covariance $\Sigma_{{}_{\textrm{SGD}}}(w_{\pm})$.
```

> [!notation]
> - $\gamma$ — the step size of the stochastic gradient flow: the size of one step of the stochastic gradient descent it models.
> - $g_t$ — the Brownian motion that drives the stochastic gradient flow.

## Remarks

- The source writes the loss as `L` and the design matrix as `X`; this note writes the loss through $\mathcal{L}$, the wiki's symbol for the training objective ([[Notation]]), and keeps $X$ for the matrix of training inputs.
- The two halves $w_+$ and $w_-$ of the parameters of a [[Diagonal linear network (definition)|diagonal linear network]] are driven with opposite signs, which keeps their difference of squares, the coefficient vector, on the dynamics.
- The source models SGD with batch size one for clarity and states that the analysis holds for mini-batch SGD with and without replacement through an effective step size (Section 2.1).
- This is a condition on the algorithm alone; it is the continuous-time counterpart that [[pesme2021sgd]] analyses, and its Theorem 1 is stated for it.
- The structure of the noise is what the analysis uses: the noise lies in the span of the inputs and vanishes at the optimum, and the source notes that the characterization of the implicit bias would not hold for isotropic noise (Section 4.1).
