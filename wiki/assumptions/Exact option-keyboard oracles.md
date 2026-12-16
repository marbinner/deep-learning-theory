---
type: assumption
summary: "A policy oracle solves each queried linear task exactly, and a meta-policy trainer returns an optimal option-keyboard meta-policy whenever one exists."
axis: algorithm
source: "[[alegre2025constructing]]"
locator: "Appendix A.3, Assumptions 1 and 2"
review: draft
---

The analysis assumes two **exact option-keyboard oracles**: a procedure NewPolicy returns an optimal policy for every queried task weight, and for every supervised weight set, if an optimal policy for a task is expressible by the option keyboard over the current base policies, the procedure TrainOK returns a meta-policy whose induced option keyboard is optimal for that task.

```quote
We start the proof by stating two assumptions on which the theorem relies:

Assumption 1. NewPolicy($\bm{\mathbf{w}}$) returns an optimal policy, $\pi_{\bm{\mathbf{w}}}^{*}$, for the given task $\bm{\mathbf{w}}$.

Assumption 2. For all $\bm{\mathbf{w}}\in\mathcal{W}^{\text{sup}}$, if an optimal policy $\pi_{\bm{\mathbf{w}}}^{*}\in\Pi^{\text{OK}}(\Pi)$, then TrainOK($\omega,\mathcal{W}^{\text{sup}},\Pi$) (Alg. 3) returns a meta-policy, $\omega$, s.t. $\pi^{\text{OK}}_{\omega}(\cdot,\bm{\mathbf{w}};\Pi)$ is optimal w.r.t. task $\bm{\mathbf{w}}$.
```

## Remarks

- The source says these assumptions are needed because the proof relies on a partial convex coverage set containing only exactly optimal policies; without exactness it can prove convergence only to an approximate coverage set.
