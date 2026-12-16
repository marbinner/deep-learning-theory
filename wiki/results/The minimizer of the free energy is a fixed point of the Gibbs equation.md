---
type: result
summary: Under convexity, smoothness and a confining reference potential, the free energy has a unique minimizer, which is the normalized Gibbs weight of its own first variation.
rigor: proved
kind: proposition
provenance: published
source: "[[hu2021mean]]"
locator: "Proposition 2.5"
assumes: ["[[Convex measure-valued objective with smooth first variation]]", "[[Bounded below measure-valued objective]]", "[[Confining smooth reference potential]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
uses: ["[[Free energy of a measure-valued objective]]"]
about: ["[[Mean-field Langevin dynamics]]"]
review: draft
---

Let $G$ satisfy [[Convex measure-valued objective with smooth first variation]], let the reference density be $g\propto\mathrm{e}^{-U}$ with $U$ satisfying [[Confining smooth reference potential]], and let $\tau>0$. The [[Free energy of a measure-valued objective|free energy]] $F_\tau(\rho)=G(\rho)+\tau\,\operatorname{Ent}(\rho\mid\nu)$ has a unique minimizer $\rho^\star_\tau$, it is absolutely continuous with a positive density, and a distribution $\rho^\star_\tau$ is a minimizer if and only if

$$V[\rho^\star_\tau](\theta)+\tau\log\rho^\star_\tau(\theta)+\tau U(\theta)=\text{constant}$$

for almost every $\theta$. Equivalently, the minimizer is the normalized Gibbs weight of its own first variation,

$$\rho^\star_\tau(\theta)=\frac{1}{Z_\tau}\exp\left(-\frac{V[\rho^\star_\tau](\theta)}{\tau}-U(\theta)\right),\qquad Z_\tau=\int_{\mathbb{R}^D}\exp\left(-\frac{V[\rho^\star_\tau](\theta)}{\tau}-U(\theta)\right)\mathrm{d}\theta.$$

> [!notation]
> - $\rho$ — a probability distribution on the parameter space; a starred superscript with subscript tau denotes the minimizer at temperature tau.
> - $G$ — the measure-valued objective.
> - $V$ — the first variation of $G$ at a distribution.
> - $F$ — the free energy; a subscript denotes the temperature.
> - $\tau$ — the temperature.
> - $U$ — the potential of the reference Gibbs density.
> - $\nu$ — the reference measure of the entropy, with density $g\propto\mathrm{e}^{-U}$.
> - $g$ — the density of the reference measure.
> - $Z$ — the normalizing constant; a subscript denotes the temperature.
> - $D$ — the dimension of the parameter space of one particle.
> - $\operatorname{Ent}$ — the relative entropy of one measure with respect to another.

```quote
#### Proposition 2.5 .

Under Assumption 2.1 and 2.2, the function $V^{\sigma}$ has a unique minimizer absolutely continuous with respect to Lebesgue measure $\ell$, and belonging to ${\cal P}_{2}(\mathbb{R}^{d})$. Moreover, $m^{*}\in{\cal P}_{2}(\mathbb{R}^{d})=\argmin\limits_{m\in{\cal P}(\mathbb{R}^{d})}V^{\sigma}(m)$ if and only if $m^{*}$ is equivalent to Lebesgue measure and

$$\frac{\delta F}{\delta m}(m^{*},\cdot)+\frac{\sigma^{2}}{2}\log(m^{*})+\frac{\sigma^{2}}{2}U\penalty\ \text{ is a constant, }\ell-a.s.,$$

(2.4)

where we abuse the notation, still denoting by $m^{*}$ the density with respect to Lebesgue measure.
```

## Proof

In the source, the uniqueness follows from strict convexity of the relative entropy; the first-order condition is obtained from the convexity inequality and the fact that the entropy term makes the minimizer positive everywhere ([[hu2021mean]], Proposition 2.5 and its proof). [[chizat2022mean]], Proposition 2.3, proves the same characterization with Lebesgue entropy and the first variation in place of the functional derivative.

## Remarks

- The source writes the minimizer as `m^*`, the distribution as `m`, the objective as `F`, the functional derivative as `\delta F/\delta m`, the temperature through `\sigma^2/2`, the intrinsic derivative as `D_mF`, and the reference potential as `U`. Here $\tau=\sigma^2/2$ and $V$ is the first variation of the measure-valued objective.
- The equation is nonlinear: the right-hand side is the Gibbs weight of the first variation evaluated at the minimizer itself, not a fixed potential. It is the mean-field analogue of the Gibbs stationary distribution of the [[Overdamped Langevin diffusion]].
