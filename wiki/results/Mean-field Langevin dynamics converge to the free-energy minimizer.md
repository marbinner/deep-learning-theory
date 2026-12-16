---
type: result
summary: Under convexity, smoothness, a confining reference potential and an initial law with a moment above order two, the laws of mean-field Langevin dynamics converge in 2-Wasserstein distance to the free-energy minimizer.
rigor: proved
kind: theorem
provenance: published
source: "[[hu2021mean]]"
locator: "Theorem 2.11"
assumes: ["[[Convex measure-valued objective with smooth first variation]]", "[[Bounded below measure-valued objective]]", "[[Confining smooth reference potential]]", "[[Bounded Lipschitz gradient of the first variation]]", "[[Initial distribution with a finite moment above order two]]"]
independent-of: [data, target, architecture, algorithm, regime]
uses: ["[[Free energy of a measure-valued objective]]", "[[Mean-field Langevin dynamics (definition)]]"]
quantity: ["[[Free energy of a measure-valued objective]]"]
about: ["[[Mean-field Langevin dynamics]]"]
review: draft
---

Let the measure-valued objective $G$ satisfy [[Convex measure-valued objective with smooth first variation]], let the reference potential $U$ satisfy [[Confining smooth reference potential]], let $\nabla V[\rho]$ satisfy [[Bounded Lipschitz gradient of the first variation]], and let the initial law $\rho_0$ satisfy [[Initial distribution with a finite moment above order two]]. For temperature $\tau>0$, let $\rho_t$ be the law of the mean-field Langevin dynamics at temperature $\tau$ with reference potential $U$. Then the unique minimizer $\rho^\star_\tau$ of the [[Free energy of a measure-valued objective|free energy]] $F_\tau$ is an invariant measure of the dynamics, and

$$\lim_{t\to\infty}W_2(\rho_t,\rho^\star_\tau)=0,$$

where $W_2$ is the $2$-Wasserstein distance on probability measures on $\mathbb{R}^D$.

> [!notation]
> - $\rho$ — a probability distribution on the parameter space; subscripts denote times and a starred superscript with subscript tau denotes the minimizer at temperature tau.
> - $G$ — the measure-valued objective.
> - $V$ — the first variation of $G$ at a distribution.
> - $U$ — the potential of the reference Gibbs density.
> - $F$ — the free energy; its subscript denotes the temperature.
> - $\tau$ — the temperature.
> - $W_2$ — the $2$-Wasserstein distance.
> - $D$ — the dimension of the parameter space of one particle.

```quote
#### Theorem 2.11 .

Let Assumption 2.1, 2.2 and 2.7
hold true and $m_{0}\in\cup_{p>2}{\cal P}_{p}(\mathbb{R}^{d})$. Denote by $(m_{t})_{t\in\mathbb{R}^{+}}$ the flow of marginal laws of the solution to (2.5). There exists an invariant measure of (2.5) equal to $m^{*}:=\argmin\limits_{m}V^{\sigma}(m)$, and $\lim_{t\rightarrow\infty}{\cal W}_{2}(m_{t},m^{*})=0$.
```

## Proof

In the source, Theorem 2.11 follows from the dissipation identity of Theorem 2.9 and a LaSalle invariance argument using the HWI inequality ([[hu2021mean]], Section 2 and the proof of Theorem 2.11). The statement gives no rate; a quantitative rate under a uniform log-Sobolev inequality is the subject of [[Mean-field Langevin dynamics converge exponentially under a uniform log-Sobolev inequality]].

## Remarks

- The source writes the initial law as `m_0`, the flow as `m_t`, the minimizer as `m^*`, the free energy as `V^\sigma`, the temperature through `\sigma^2/2`, and the reference potential as `U`; here $\rho_t$, $\rho^\star_\tau$, $F_\tau$ and $\tau$ are used, with the same reference density proportional to $\mathrm{e}^{-U}$.
- The hypothesis on the objective includes convexity and boundedness from below, smoothness of the first variation, and the moment condition on the initial law; the theorem proves convergence of the marginal law, not of the finite-particle algorithm. For the convergence of noisy SGD at finite width, see [[Noisy SGD converges to the regularized risk minimizer in the mean-field limit]].
- The source notes in Remark 2.12 that exponential convergence is possible under extra conditions on the coefficients, which are separate from the assumptions of this theorem.
