---
type: assumption
summary: For every positive temperature the entropy-regularized free energy has a minimizer.
axis: objective
source: "[[chizat2022mean]]"
locator: "Section 2.2, Proposition 2.3"
review: draft
---

Let $G$ be the measure-valued objective, and let the free energy $F_\tau$ be the objective plus $\tau$ times the entropy with respect to Lebesgue measure. For every temperature $\tau>0$, $F_\tau$ admits a minimizer $\mu^\star_\tau$ over probability measures with finite second moment. The source states this together with convexity of $G$ in Assumption 2, and Proposition 2.3 then uses the minimizer of $F$ under Assumptions 1 and 2.

> [!notation]
> - $G$ — the measure-valued objective.
> - $F$ — the free energy; its subscript is the temperature.
> - $\tau$ — the temperature.
> - $\mu$ — a probability measure on the parameter space; a starred superscript with subscript tau denotes the minimizer at temperature tau.

```quote
Under Assumption 1 and 2, the minimizer $\mu^{*}_{\tau}$ of $F$ is unique and satisfies

$$\mu^{*}_{\tau}\propto e^{-V[\mu^{*}_{\tau}]/\tau}.$$
```

## Remarks

- The source writes the objective as `G`, the entropy as `H`, the temperature as `\tau`, and the minimizer as `\mu^{*}_{\tau}`; here the minimizer is written $\mu^\star_\tau$. The source's Assumption 2 states that $G$ is convex and that $F_\tau=G+\tau H$ admits a minimizer at every temperature; convexity is recorded in [[Convex measure-valued objective with smooth first variation]], and this note records the existence of the minimizer.
- The minimizer is used as the target $\mu^\star_{\tau_t}$ of the annealed dynamics and as the unique fixed point of the free-energy characterization in [[The minimizer of the free energy is a fixed point of the Gibbs equation]].
