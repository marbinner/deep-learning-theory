---
type: assumption
summary: The parameter increments of the residual blocks are exact discretizations of diffusion processes, so that they shrink like the square root of the layer step.
axis: initialization
source: "[[peluchetti2019infinitely]]"
locator: "Assumption 3.1"
review: draft
---

The weights and biases of the residual blocks of an [[Euler-residual network]] are the exact discretizations at the times $t = \Delta t, 2\Delta t, \dots, T$ of two diffusion processes: a matrix process $\Gamma_t$ with values in $\mathbb{R}^{D \times D}$ and a vector process $\beta_t$ with values in $\mathbb{R}^D$ solving

$$\mathrm{d}\Gamma_t = \nu^W \,\mathrm{d}t + \mathrm{d}\widetilde{\Gamma}_t, \qquad \mathrm{d}\beta_t = \nu^b \,\mathrm{d}t + \sigma^b \,\mathrm{d}Z_t,$$

with constant drifts $\nu^W \in \mathbb{R}^{D \times D}$ and $\nu^b \in \mathbb{R}^D$, and the block of the network at time $t$ built from the increments

$$\Delta \Gamma_t = \nu^W \Delta t + \varepsilon_t \sqrt{\Delta t}, \qquad \Delta \beta_t = \nu^b \Delta t + \zeta_t \sqrt{\Delta t},$$

where the stacked $\varepsilon_t$ and $\zeta_t$ are Gaussian, independent across layers, with covariances that do not depend on $t$. The increments therefore shrink like $\sqrt{\Delta t}$ as the depth grows at a fixed terminal time, which is what the source's Assumption 3.1 requires of them for the diffusion limit to exist: the increments must eventually vanish, which the paper attributes to the continuity of the paths of the limiting diffusion process (Section 3).

> [!notation]
> - $\Gamma_t$, $\beta_t$ — the diffusion processes whose increments are the weights and the biases of the residual blocks; matrix- and vector-valued.
> - $\varepsilon_t$, $\zeta_t$ — the Gaussian unit increments, stacked into vectors, of the two diffusions.
> - $D$ — the width of the state: every $h_t$ lies in $\mathbb{R}^D$.
> - $T$ — the terminal time of the flow, held fixed as the depth grows.
> - $Z_t$ — the Brownian motion that drives $\beta_t$.
> - $\Xi_t$ — the $D$-dimensional Brownian motion that drives $\Gamma_t$ and, in the limit, the diffusion.
> - $\nu$ — the drift of a diffusion, written with a superscript that names which one: $\nu^W$ the drift of the weights, $\nu^b$ the drift of the biases.

```quote
#### Assumption 3.1 (Parameters distribution and scaling) . [...] Then the discretizations of $W_{t}$ and $b_{t}$ admit the (exact) representations: [...] for $t=\Delta t,\dots,T$ where $\mathcal{N}$ stands for the multivariate Gaussian distribution. We will consider residual blocks where $A_{t}=\Delta W_{t}$ and $a_{t}=\Delta b_{t}$: [...] Thus Assumption 3.1 covers the case where the parameters are independently and identically distributed across layers according to an arbitrary multivariate Gaussian distribution, up to the required scaling which is necessary to obtain the desired diffusion limit.
```

## Remarks

- The source writes the blocks as `$\bm{x}_{t+\Delta t}=\bm{x}_{t}+\phi(A_{t}\psi(\bm{x}_{t})+a_{t})$` with `$A_{t}=\Delta W_{t}$` and `$a_{t}=\Delta b_{t}$`; here the block is the residual function of [[Residual connection]] applied to the state, and the symbols `$W$`, `$b$`, `$A$`, `$a$`, `$\varepsilon$` and `$D$` are taken here by other quantities in this wiki or clash with one another, so this note gives the same equations the names $\Gamma_t$, $\beta_t$, $\varepsilon_t$, $\zeta_t$. The two activations of the source are kept apart below where the theorem needs them.
- The condition covers i.i.d. Gaussian parameters across layers up to the $\sqrt{\Delta t}$ scaling, and extends to time-dependent covariances and to parameters correlated across layers through the driving diffusions (Section 3.2 of the source).
- A fixed i.i.d. initialization does not satisfy the condition: its increments do not shrink with the depth, and the source shows that the resulting deep networks lose their dependence on the input and concentrate on restrictive families of functions (Section 1, Figure 1). The stronger condition [[Fully independent shrinking parameter increments]] adds the $D^{-1/2}$ width scaling of the weights.
