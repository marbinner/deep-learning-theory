---
type: assumption
summary: The dynamics adds independent isotropic Gaussian noise with a scalar coefficient and alpha-stable Lévy noise with independent identically distributed components to the gradient step.
axis: algorithm
source: "[[nguyen2019first]]"
locator: "Equations (6)–(7) and Section 3"
review: draft
---

For a step size $\eta>0$, noise amplitude $\varepsilon>0$, Gaussian scale $\sigma_{\mathrm{g}}>0$ and tail index $\alpha\in(0,2]$, consider the continuous-time process $\theta(t)$ solving

$$\mathrm{d}\theta(t)=-\nabla_\theta\mathcal{L}(\theta(t^-))\,\mathrm{d}t+\varepsilon\sigma_{\mathrm{g}}\,\mathrm{d}Z_t+\varepsilon\,\mathrm{d}J_t^\alpha,$$

and its Euler discretization

$$\theta_{k+1}=\theta_k-\eta\nabla_\theta\mathcal{L}(\theta_k)+\varepsilon\sigma_{\mathrm{g}}\eta^{1/2}\xi_k+\varepsilon\eta^{1/\alpha}\zeta_k,$$

where $Z_t$ is a standard $p$-dimensional Brownian motion, $J_t^\alpha$ is a $p$-dimensional $\alpha$-stable Lévy motion with independent components, the vectors $\xi_k$ are independent standard Gaussian vectors, and the components of $\zeta_k$ are independent symmetric $\alpha$-stable random variables with unit scale.

```quote
More precisely, we consider a stochastic differential equation with both a Brownian term and a Lévy term, and its Euler discretization as follows [21]:

[...]
with independent and identically distributed (i.i.d.) variables $\xi_{k}\sim\mathcal{N}(0,I)$ where $I$ is the identity matrix, the components of $\zeta_{k}$ are i.i.d with $\mathcal{S}\alpha\mathcal{S}(1)$ distribution, and $\varepsilon$ is the amplitude of the noise. This dynamics includes (4) and (5) as special cases.
```

> [!notation]
> - $\varepsilon$ — the amplitude of both noise components.
> - $\sigma_{\mathrm{g}}$ — the scalar scale of the Gaussian noise component; the source writes it `\sigma`.
> - $\alpha$ — the tail index of the stable noise.
> - $Z_t$ — a standard Brownian motion in parameter space.
> - $J_t^\alpha$ — an $\alpha$-stable Lévy motion with independent coordinates.
> - $\xi_k$ — the standard Gaussian vector added at step $k$.
> - $\zeta_k$ — the symmetric $\alpha$-stable vector added at step $k$.

## Remarks

- The source writes the parameters as `W`, the Brownian motion as `B(t)` and the Gaussian scale as `\sigma`; the wiki writes $\theta$, $Z_t$ and $\sigma_{\mathrm{g}}$, because $B$ is the batch size and $\sigma$ is the standard deviation of the label noise.
- The Gaussian noise is isotropic because its coefficient is a scalar; the stable Lévy motion has independent identically distributed components, which the source does not call isotropic. It is not a general state-dependent or anisotropic covariance.
