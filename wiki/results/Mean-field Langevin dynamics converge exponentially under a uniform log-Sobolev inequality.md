---
type: result
summary: Under a uniform log-Sobolev inequality on the proximal Gibbs measures, the free-energy gap of mean-field Langevin dynamics decays exponentially at twice the temperature times the log-Sobolev constant.
rigor: proved
kind: theorem
provenance: published
source: "[[nitanda2022convex]]"
locator: "Section 3.2, Theorem 1"
assumes: ["[[Convex measure-valued objective with smooth first variation]]", "[[Uniform log-Sobolev inequality along the dynamics]]", "[[Initial distribution with finite entropy and second moment]]"]
independent-of: [data, target, architecture]
uses: ["[[Free energy of a measure-valued objective]]", "[[Mean-field Langevin dynamics (definition)]]"]
quantity: ["[[Free energy of a measure-valued objective]]"]
about: ["[[Mean-field Langevin dynamics]]"]
review: draft
---

Let the measure-valued objective $G$ satisfy [[Convex measure-valued objective with smooth first variation]], and assume the Lebesgue reference measure $g\equiv1$ and the [[Uniform log-Sobolev inequality along the dynamics|uniform log-Sobolev inequality]] with constant $\kappa_\tau>0$ at temperature $\tau>0$. Start from an initial law $\rho_0$ satisfying [[Initial distribution with finite entropy and second moment]], so that its entropy and second moment are finite and the initial free-energy gap is finite. Let $\rho_t$ solve the [[Mean-field Langevin dynamics (definition)|mean-field Langevin dynamics]] at temperature $\tau$ and let $\rho^\star_\tau$ be the minimizer of the [[Free energy of a measure-valued objective|free energy]] $F_\tau(\rho)=G(\rho)+\tau\int\rho\log\rho$. Then for all $t\ge0$,

$$F_\tau(\rho_t)-F_\tau(\rho^\star_\tau)\le\exp(-2\kappa_\tau\tau t)\bigl(F_\tau(\rho_0)-F_\tau(\rho^\star_\tau)\bigr).$$

The rate is twice the product of the temperature and the log-Sobolev constant of the proximal Gibbs measures; in the linear case $G(\rho)=\int V\,\mathrm{d}\rho$ it reduces to the exponential convergence of the overdamped Langevin diffusion under a log-Sobolev inequality.

> [!notation]
> - $\rho$ — a probability distribution on the parameter space; subscripts denote times and a starred superscript with subscript tau denotes the minimizer at temperature tau.
> - $G$ — the measure-valued objective.
> - $F$ — the free energy; its subscript denotes the temperature.
> - $\tau$ — the temperature.
> - $\kappa$ — the log-Sobolev constant of the proximal Gibbs measures; its subscript is the temperature.
> - $g$ — the density of the reference measure; it is identically one for Lebesgue.

```quote
#### Theorem 1 .

Let $\{q_{t}\}_{t\geq 0}$ be the evolution described by (8).
Under Assumption 1, 2, we get for $t\geq 0$,

$$\mathcal{L}(q_{t})-\mathcal{L}(q_{*})\leq\exp(-2\alpha\lambda t)(\mathcal{L}(q_{0})-\mathcal{L}(q_{*})).$$
```

## Proof

In the source, the proof differentiates the objective along the Fokker–Planck equation, uses the proximal Gibbs distribution to write the dissipation as the squared temperature times the Fisher information, applies the log-Sobolev inequality, and uses the strong-convexity inequality of Proposition 1; Grönwall's inequality then gives the displayed estimate ([[nitanda2022convex]], Theorem 1 and its proof). [[chizat2022mean]], Theorem 3.2, proves the same exponential estimate with the same rate under the uniform log-Sobolev inequality, and Corollary 3.3 bounds the relative entropy and squared Wasserstein distance to the minimizer by the same exponential factor.

## Remarks

- The source writes the distribution as `q_t`, the initial law as `q_0`, the minimizer as `q_*`, the objective plus entropy as `\mathcal{L}`, the log-Sobolev constant as `\alpha`, and the temperature as `\lambda`; here they are $\rho_t$, $\rho_0$, $\rho^\star_\tau$, $F_\tau$, $\kappa_\tau$ and $\tau$. The source's objective is the measure-valued objective plus the temperature times the expectation of the log density, which is $F_\tau$ with the Lebesgue reference.
- The theorem assumes the log-Sobolev inequality for the proximal Gibbs measure uniformly over distributions, not the log-Sobolev inequality of a single fixed Gibbs measure; in the linear case the two coincide. [[chizat2022mean]] states after the proof of Theorem 3.2 that the inequality may be required only on a sublevel set of the free energy.
- The bound depends on the initial free-energy gap and decays exponentially at rate $2\kappa_\tau\tau$; the dependence of $\kappa_\tau$ on $\tau$ is what controls the temperature dependence, and it degrades exponentially as $\tau\downarrow0$ in the two-layer example below.
