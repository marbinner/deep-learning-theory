---
type: definition
kind: quantity
summary: For a measure-valued objective and a temperature, the objective plus the temperature times the entropy of the distribution relative to a reference measure.
source: "[[chizat2022mean]]"
locator: "Section 1, Eq. (1)"
review: draft
---

For a measure-valued objective $G$ on probability distributions on $\mathbb{R}^D$, a temperature $\tau>0$, and a reference measure $\nu$ with density $g$ (the Lebesgue measure, $g\equiv1$, in the standard case), the **free energy** of a probability distribution $\rho$ with density also written $\rho$ is

$$F_\tau(\rho)=G(\rho)+\tau\,\operatorname{Ent}(\rho\mid\nu),\qquad \operatorname{Ent}(\rho\mid\nu)=\int_{\mathbb{R}^D}\rho(\theta)\log\frac{\rho(\theta)}{g(\theta)}\,\mathrm{d}\theta,$$

when the integral is finite. With the Lebesgue reference this is $F_\tau(\rho)=G(\rho)+\tau\int\rho\log\rho$, the source's $G(\rho)+\tau H(\rho)$. When $\nu$ has density $g=\mathrm{e}^{-U}$, the entropy is relative to the Gibbs weight $\mathrm{e}^{-U}$ and the free energy adds the potential $U$ to the effective drift.

The free energy is the quantity that the mean-field Langevin dynamics decreases. The entropy term rewards spreading of the distribution and the temperature $\tau$ sets its weight against the objective $G$; at $\tau=0$ the free energy is the unregularized objective.

> [!notation]
> - $\rho$ — a probability distribution on the parameter space $\mathbb{R}^D$, identified with its density when it has one.
> - $G$ — the measure-valued objective.
> - $F$ — the free energy; a subscript gives the temperature.
> - $\tau$ — the temperature, or regularization parameter, that multiplies the entropy.
> - $\nu$ — the reference measure of the entropy, with density $g$.
> - $g$ — the density of the reference measure; it is identically one for the Lebesgue reference.
> - $U$ — the potential when the reference density is proportional to $\mathrm{e}^{-U}$.
> - $\operatorname{Ent}$ — the relative entropy of a distribution with respect to the reference measure.
> - $D$ — the dimension of the parameter space of one particle.

```quote
Our goal is to solve problems of the form

$$\min_{\mu\in\mathcal{P}_{2}^{\text{a}}(\mathbb{R}^{d})}F_{\tau}(\mu)\quad\text{where}\quad F_{\tau}(\mu):=G(\mu)+\tau H(\mu)$$

(1)

with $H(\mu)\coloneqq\int\log(\frac{\mathrm{d}\mu}{\mathrm{d}x})\mathrm{d}\mu$ the entropy of $\mu$ and $\tau>0$ the regularization/temperature parameter.
```

## Remarks

- The source writes the distribution as `\mu`, the parameter dimension as `d`, the free energy as `F_\tau` and the entropy as `H`. This note uses $\rho$ for the distribution, $D$ for the parameter dimension, and $\operatorname{Ent}$ for entropy, because the source also uses `\mu` for the mean of a distribution in other notes and `H` is the Hessian in the wiki notation.
- The general reference measure $\nu$ with density $\mathrm{e}^{-U}$ is the form used by [[hu2021mean]] (Section 2, Eq. (2.1) and Assumption 2.2), where the free energy is the objective plus half the noise variance times entropy and the temperature is $\tau=\sigma^2/2$. Taking $g\equiv1$ gives the form of [[chizat2022mean]] and [[nitanda2022convex]].
