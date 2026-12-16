---
type: result
summary: Along mean-field Langevin dynamics the free energy decreases exactly by the time integral of the squared drift, including the entropy gradient and the reference potential gradient.
rigor: proved
kind: theorem
provenance: published
source: "[[hu2021mean]]"
locator: "Theorem 2.9"
assumes: ["[[Confining smooth reference potential]]", "[[Bounded Lipschitz gradient of the first variation]]", "[[Initial distribution with finite second moment]]"]
independent-of: [data, target, architecture, algorithm, regime]
uses: ["[[Free energy of a measure-valued objective]]", "[[Mean-field Langevin dynamics (definition)]]"]
about: ["[[Mean-field Langevin dynamics]]"]
review: draft
---

Let $G$ have first variation $V[\rho]$, let the reference potential $U$ satisfy [[Confining smooth reference potential]], and let $\nabla V[\rho]$ satisfy [[Bounded Lipschitz gradient of the first variation]]. Let $\rho_t$ be the law of the mean-field Langevin dynamics at temperature $\tau>0$, started from an initial law $\rho_0$ satisfying [[Initial distribution with finite second moment]]. Then for all $t>s>0$,

$$F_\tau(\rho_t)-F_\tau(\rho_s)=-\int_s^t\int_{\mathbb{R}^D}\left\lVert\nabla V[\rho_r](\theta)+\tau\nabla\log\rho_r(\theta)+\tau\nabla U(\theta)\right\rVert^2\rho_r(\theta)\,\mathrm{d}\theta\,\mathrm{d}r,$$

where $F_\tau(\rho)=G(\rho)+\tau\operatorname{Ent}(\rho\mid\nu)$ is the free energy relative to the density $g\propto\mathrm{e}^{-U}$. In particular, $F_\tau(\rho_t)$ is non-increasing in time, and its rate of decrease is the squared norm of the drift of the dynamics.

> [!notation]
> - $\rho$ — a probability distribution on the parameter space; subscripts denote times.
> - $G$ — the measure-valued objective.
> - $V$ — the first variation of $G$ at a distribution.
> - $F$ — the free energy; its subscript denotes the temperature.
> - $\tau$ — the temperature.
> - $U$ — the potential of the reference Gibbs density.
> - $\nu$ — the reference measure of the entropy, with density $g\propto\mathrm{e}^{-U}$.
> - $g$ — the density of the reference measure.
> - $D$ — the dimension of the parameter space of one particle.
> - $\operatorname{Ent}$ — the relative entropy of one measure with respect to another.
> - $s$ — the lower time of the integration interval.
> - $r$ — the integration time.

```quote
#### Theorem 2.9 .

Let $m_{0}\in{\cal P}_{2}(\mathbb{R}^{d}).$Under Assumption 2.2 and 2.7, we have for any $t>s>0$

$\displaystyle V^{\sigma}(m_{t})-V^{\sigma}(m_{s})=-\int_{s}^{t}\int_{\mathbb{R}^{d}}\left|D_{m}F(m_{r},x)+\frac{\sigma^{2}}{2}\frac{\nabla m_{r}}{m_{r}}(x)+\frac{\sigma^{2}}{2}\nabla U(x)\right|^{2}m_{r}(x)\mathrm{d}x\mathrm{d}r.$

(2.7)
```

## Proof

The source proves the identity by generalized Itô calculus along the McKean–Vlasov flow ([[hu2021mean]], Theorem 2.9 and Remark 2.10). The same energy identity is Eq. (15) of [[chizat2022mean]], obtained there from the chain rule in Wasserstein space.

## Remarks

- The source writes the flow as `m_t`, the initial law as `m_0`, the objective as `F`, the intrinsic derivative as `D_mF`, the temperature through `\sigma^2/2`, and the free energy as `F + (\sigma^2/2)H` with entropy `H` relative to the reference density `\mathrm{e}^{-U}`; here $\rho$, $G$, $\nabla V[\rho]$, $\tau=\sigma^2/2$, $U$ and $F_\tau$ are used. In the Lebesgue reference case the identity is the decrease given by the squared norm of the gradient of the first variation plus the temperature times the score of the density.
- The convexity of $G$ is not needed for this identity. It expresses the Wasserstein gradient-flow structure: the free energy is the Lyapunov functional of the dynamics, and the integrand is zero exactly at a stationary point, which is the Gibbs fixed point of [[The minimizer of the free energy is a fixed point of the Gibbs equation]] when the free energy is strictly convex.
