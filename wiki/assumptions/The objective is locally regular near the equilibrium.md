---
type: assumption
summary: On a bounded position set the training objective is once continuously differentiable with a locally Lipschitz gradient, and the second-moment map of the optimizer is locally Lipschitz, the local regularity the residence estimates assume.
axis: objective
source: "[[wang2026residence]]"
locator: "Section 3.1, Assumption 1 (M1)"
review: draft
---

On a bounded open position set $V$, the training objective is once continuously differentiable with a locally Lipschitz gradient, and the second-moment map of the optimizer is locally Lipschitz there:

$$F \text{ is continuously differentiable on } V, \quad \nabla F \text{ is locally Lipschitz on } V, \quad \Psi: V\to(0,\infty)^{d} \text{ is locally Lipschitz} .$$

```quote
- (M1)

Regularity.
$F\in C^{1}(V)$ has locally Lipschitz gradient on $V$, and
$S:V\to(0,\infty)^{d}$ is locally Lipschitz.
```

> [!notation]
> - $F$ — the training objective as a function of the parameters: the population loss whose gradient the sampled gradient estimates on average, as in [[The AdamW state field]].
> - $V$ — the bounded open position set on which the regularity holds; the source states the global version on all of $\mathbb{R}^d$ (Assumption 1′ (M1′)).
> - $\Psi$ — the second-moment map of the optimizer: the coordinatewise expected squared sampled gradient, as in [[The AdamW state field]]; the source writes it `S`.

## Remarks

- The source states this as part (M1) of its Assumption 1, the local objective and sampling assumption; this note keeps the regularity part, and [[The sampled gradient of AdamW has a bounded moment of order between one and two]] keeps the moment part (M3).
- This is local regularity near the equilibrium, not global smoothness: it says nothing about critical points or curvature away from the neighborhood, which [[The objective is smooth near its critical points and its critical values are isolated]] and [[The objective is coercive]] condition for the source's global results.
- The condition is on the objective and the optimizer's second-moment map as functions of the parameters; it is what makes the state field of [[The AdamW state field]] well defined and its trajectories unique near the equilibrium.