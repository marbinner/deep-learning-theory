---
type: result
summary: Under a uniform log-Sobolev inequality with an exponentially decaying constant and a logarithmic cooling schedule, the annealed dynamics converges in value to the unregularized minimum at a logarithmic rate.
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2022mean]]"
locator: "Section 4, Theorem 4.1; Section 1.1"
assumes: ["[[Convex measure-valued objective with smooth first variation]]", "[[Bounded below measure-valued objective]]", "[[Bounded Lipschitz gradient of the first variation]]", "[[Free energy admits a minimizer at every temperature]]", "[[Uniform log-Sobolev inequality along the dynamics]]", "[[Exponential lower bound on the log-Sobolev constant]]", "[[Logarithmic cooling schedule]]", "[[Initial distribution with finite second moment and finite free energy]]"]
independent-of: [data, target, architecture]
uses: ["[[Free energy of a measure-valued objective]]", "[[Mean-field Langevin dynamics (definition)]]"]
quantity: ["[[Free energy of a measure-valued objective]]"]
about: ["[[Mean-field Langevin dynamics]]"]
review: draft
---

Let $G$ satisfy [[Convex measure-valued objective with smooth first variation]], let $\nabla V[\rho]$ satisfy [[Bounded Lipschitz gradient of the first variation]], let the free energy $F_\tau$ admit a minimizer at every temperature $\tau>0$ as in [[Free energy admits a minimizer at every temperature]], and take the reference measure to be Lebesgue ($g\equiv1$, $U\equiv0$). Suppose the [[Uniform log-Sobolev inequality along the dynamics|uniform log-Sobolev inequality]] holds for every temperature $\tau>0$ with constant $\kappa_\tau$ satisfying [[Exponential lower bound on the log-Sobolev constant]], and let the temperature follow [[Logarithmic cooling schedule]] with $\alpha>\alpha^\star$ (larger than the constant in that lower bound). Start the annealed mean-field Langevin dynamics from a distribution $\rho_0$ satisfying [[Initial distribution with finite second moment and finite free energy]]. Then for every $\varepsilon>0$ there exist constants $C,C'>0$ such that for all sufficiently large $t$,

$$F_{\tau_t}(\rho_t)-F_{\tau_t}(\rho^\star_{\tau_t})\le C\,t^{-(1-\frac{\alpha^\star}{\alpha}-\varepsilon)},\qquad G(\rho_t)-\inf_{\rho}G(\rho)\le C'\frac{\log\log t}{\log t},$$

where $F_{\tau_t}$ is the free energy at the current temperature $\tau_t$ and $\rho^\star_{\tau_t}$ its minimizer. Thus the annealed dynamics converges in value to the minimum of the unregularized objective, at a logarithmic-in-time rate in the last display.

> [!notation]
> - $\rho$ — a probability distribution on the parameter space; subscripts denote times and a starred superscript with subscript tau denotes the minimizer at temperature tau.
> - $G$ — the measure-valued objective.
> - $V$ — the first variation of $G$ at a distribution, with its gradient in the particle parameter written $\nabla V$.
> - $F$ — the free energy; its subscript denotes the current temperature.
> - $\tau$ — the temperature; a subscript t denotes its time-dependent value.
> - $\alpha$ — the numerator of the logarithmic schedule; a starred superscript denotes the exponent in the log-Sobolev lower bound.
> - $\kappa$ — the log-Sobolev constant at a temperature.
> - $C$ — a positive constant depending on the data of the statement and on the accuracy parameter.
> - $\varepsilon$ — an arbitrary positive accuracy parameter in the exponent.
> - $g$ — the density of the reference measure; it is identically one for Lebesgue.
> - $U$ — the potential of the reference Gibbs density; it is identically zero for Lebesgue.

```quote
We study the annealed dynamics where the noise $\tau=\tau_{t}$ is time-dependent and decays as $\alpha/\log(t)$ and prove that for $\alpha>0$ large enough, $G(\mu_{t})$ converges towards the minimum of the unregularized functional $F_{0}=G$ (Theorem 4.1).
```

## Proof

In the source, the excess free energy relative to the regularization path is differentiated along the time-inhomogeneous Fokker–Planck equation; the log-Sobolev inequality controls the dissipation, the entropy sandwich converts the Fisher information into the excess free energy, and Lemma 4.2 bounds the entropy term coming from the time-dependent temperature by the excess free energy; with the logarithmic temperature schedule and a lower bound on the log-Sobolev constant, a Grönwall argument yields the first display, and a Gaussian smoothing argument bounds the regularization path gap by order temperature times a logarithm to yield the second ([[chizat2022mean]], Section 4 and the proof of Theorem 4.1).

## Remarks

- The source writes the distribution as `\mu_t` and `\mu_0`, the free energy as `F_\tau` and its minimizer as `\mu^*_\tau`, and the log-Sobolev constant as `\rho_\tau`; here they are $\rho_t$, $\rho_0$, $F_\tau$, $\rho^\star_\tau$ and $\kappa_\tau$.
- The source states that the logarithmic decay of the temperature cannot be improved in general: in the linear case `G(\mu)=\int V\,\mathrm{d}\mu`, convergence is lost if the temperature decays faster, and even the schedule proportional to one over the log fails for a coefficient that is too small. The two time scales are visible in the two displays: the distribution approaches the regularization path at a polynomial rate, while the regularization path approaches the unregularized minimum only logarithmically.
- The result is about the law of the mean-field dynamics, not about a finite-particle algorithm with a fixed width or step size.
