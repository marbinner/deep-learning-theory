---
type: assumption
summary: The measure-valued objective takes values above a finite constant on distributions with finite second moment.
axis: objective
source: "[[hu2021mean]]"
locator: "Section 2, Assumption 2.1"
review: draft
---

Let $G$ be a functional on probability distributions on $\mathbb{R}^D$ with finite second moment. The condition holds if there is a finite constant $C_G$ such that $G(\rho)\ge C_G$ for every such distribution $\rho$. It rules out a measure-valued objective that decreases without limit and is needed for the existence and characterization of the free-energy minimizer.

> [!notation]
> - $G$ — the measure-valued objective.
> - $\rho$ — a probability distribution on the parameter space.
> - $D$ — the dimension of the parameter space of one particle.
> - $C_G$ — a finite lower bound on the objective.

```quote
#### Assumption 2.1 .

Assume that $F\in{\cal C}^{1}$ is convex and bounded from below.
```

## Remarks

- The source states convexity, differentiability and boundedness together in Assumption 2.1, writing the objective as `F`; this note records only the boundedness condition, and convexity and the smooth first variation are in [[Convex measure-valued objective with smooth first variation]]. The source writes the parameter dimension as `d`.
- The condition is on the objective alone. The free-energy minimizer of [[The minimizer of the free energy is a fixed point of the Gibbs equation]] and the convergence statement of [[Mean-field Langevin dynamics converge to the free-energy minimizer]] use it together with convexity and the smoothness and confinement conditions listed there.
