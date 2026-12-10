---
type: assumption
summary: The shrinking parameter increments are i.i.d. Gaussian across layers, with the weights scaled by the inverse square root of the width.
axis: initialization
source: "[[peluchetti2019infinitely]]"
locator: "Assumption 3.4"
implies: ["[[Shrinking parameter increments of residual blocks]]"]
review: draft
---

The weight and bias diffusions of [[Shrinking parameter increments of residual blocks]] are driftless and isotropic,

$$\mathrm{d}\Gamma_t = \frac{\sigma_w}{\sqrt{D}} \,\mathrm{d}\Xi_t, \qquad \mathrm{d}\beta_t = \sigma_b \,\mathrm{d}Z_t,$$

with independent Brownian motions $\Xi_t$ and $Z_t$ and constants $\sigma_w, \sigma_b > 0$, so that the increments of one layer are

$$\Delta \Gamma_t = \varepsilon_t \frac{\sigma_w}{\sqrt{D}} \sqrt{\Delta t}, \qquad \Delta \beta_t = \zeta_t \sigma_b \sqrt{\Delta t},$$

with $\varepsilon_t$ and $\zeta_t$ i.i.d. standard normal. The source introduces the $D^{-1/2}$ scaling of the weights as the same scaling used to obtain Gaussian process limits in infinitely wide networks, and says this scaling has a stabilizing effect on the dynamics of the limit (its Section 3.3, before Assumption 3.4); it does not isolate the effect of the scaling in any experiment.

> [!notation]
> - $\Gamma_t$, $\beta_t$ — the diffusion processes whose increments are the weights and the biases of the residual blocks; matrix- and vector-valued.
> - $\varepsilon_t$, $\zeta_t$ — the Gaussian unit increments, stacked into vectors, of the two diffusions.
> - $D$ — the width of the state: every $h_t$ lies in $\mathbb{R}^D$.
> - $T$ — the terminal time of the flow, held fixed as the depth grows.
> - $Z_t$ — the Brownian motion that drives $\beta_t$.
> - $\Xi_t$ — the $D$-dimensional Brownian motion that drives $\Gamma_t$ and, in the limit, the diffusion.
> - $\nu$ — the drift of a diffusion, written with a superscript that names which one: $\nu^W$ the drift of the weights, $\nu^b$ the drift of the biases.

```quote
Let $W_{t}$ and $b_{t}$ be the diffusion processes respectively with values in $\mathbb{R}^{D\times D}$ and $\mathbb{R}^{D}$ solutions of: [...] for $B^{W}_{t},B^{b}_{t}$ independent BMs respectively with values in $\mathbb{R}^{D\times D},\mathbb{R}^{D}$ and scalars $\sigma_{w}>0,\sigma_{b}>0$.
```

## Remarks

- The source writes the diffusions as `$W_{t}$` and `$b_{t}$` with increments `$\Delta W_{t}=\varepsilon^{W}_{t}\frac{\sigma_{w}}{\sqrt{D}}\sqrt{\Delta t}$` and `$\Delta b_{t}=\varepsilon^{b}_{t}\sigma_{b}\sqrt{\Delta t}$`; the symbols `$W$`, `$b$` and `$\varepsilon$` are taken here by other quantities in this wiki, so this note gives the same equations the names $\Gamma_t$, $\beta_t$ and $\varepsilon_t$.
- This is the initialization the experiments of the source run: the block activation is $\tanh$, $\sigma_w^2 = \sigma_b^2 = 1$, $T = 1$ and $L = D = 500$ in the sanity check (Section 4.1), and random input and output layers on MNIST in the training experiment (Section 4.3).
- It implies [[Shrinking parameter increments of residual blocks]] with zero drift and identity covariance structure, so a result stated under the weaker condition holds here too.
