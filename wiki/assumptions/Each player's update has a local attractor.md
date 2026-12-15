---
type: assumption
summary: For fixed generator parameters the discriminator's update has a local asymptotically stable attractor that depends Lipschitz-ly on them, and the generator's update at that attractor has a local asymptotically stable attractor.
axis: algorithm
source: "[[heusel2017gans]]"
locator: "Assumption (A4)"
review: draft
---

For each fixed value $\theta$ of the generator's parameters, the ordinary differential equation of the discriminator's update,

$$\frac{\mathrm{d} u}{\mathrm{d} t} = g(\theta, u),$$

has a local asymptotically stable attractor $r(\theta)$ within a domain of attraction $G_\theta$, and the map $\theta \mapsto r(\theta)$ is Lipschitz; and the ordinary differential equation of the generator's update at that attractor,

$$\frac{\mathrm{d} \theta}{\mathrm{d} t} = h(\theta, r(\theta)),$$

has a local asymptotically stable attractor $\theta^\star$ within a domain of attraction.

```quote
For each $\bm{\theta}$, the ODE
$\dot{\bm{w}}(t)=\bm{g}\big(\bm{\theta},\bm{w}(t)\big)$
has a local asymptotically stable attractor
$\bm{\lambda}(\bm{\theta})$ within a domain of attraction $G_{\theta}$
such that $\bm{\lambda}$ is Lipschitz.
The ODE
$\dot{\bm{\theta}}(t)=\bm{h}\big(\bm{\theta}(t),\bm{\lambda}(\bm{\theta}(t))\big)$
has a local asymptotically stable
attractor $\bm{\theta}^{*}$ within a domain of attraction.$\blacktriangleleft$
```

> [!notation]
> - $g$ — the update field of the discriminator: the gradient of its loss with respect to its parameters, as in [[Two time-scale update rule]].
> - $h$ — the update field of the generator: the gradient of its loss with respect to its parameters, as in [[Two time-scale update rule]].
> - $r(\theta)$ — the attractor of the discriminator's update at fixed generator parameters $\theta$; the source writes it `\bm{\lambda}(\bm{\theta})`.
> - $G_\theta$ — the domain of attraction of the attractor $r(\theta)$.
> - $\theta^\star$ — the attractor of the generator's update at the discriminator's attractor.
> - $u$ — the parameter vector of the discriminator, as in [[Two time-scale update rule]].

## Remarks

- The source writes the discriminator's parameters as `\bm{w}` and the attractor as `\bm{\lambda}`; this note writes them as $u$ and $r$, because `$w$` and `$\lambda$` are reserved symbols of the wiki.
- The source reads the condition as: the discriminator must converge to a minimum for fixed generator parameters, and the generator, in turn, must converge to a minimum for this fixed discriminator minimum. Borkar 1997 required unique global asymptotically stable equilibria; the relaxation to local attractors is via Assumption (A6) and Theorem 2.7 in Karmakar & Bhatnagar, as the source notes.
- The source adds that the assumptions of locally stable ODEs can be ensured by an additional weight decay term in the loss function, which increases the eigenvalues of the Hessian, and thereby avoids problems with a region-wise constant discriminator that has zero second-order derivatives.
- The condition is on the deterministic update fields of the two players, not on the noisy updates of a run; the stochastic version is [[The two time-scale update converges to a stationary local Nash equilibrium]] under this condition and the conditions of the same theorem.