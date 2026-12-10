---
type: assumption
summary: The training objective is a continuous data-fidelity term on the values of the function at the training inputs, plus a positive multiple of the parameter cost.
axis: objective
source: "[[ongie2026representation]]"
locator: "Theorem 3.19, hypotheses"
review: draft
---

The training objective is a **continuous data-fidelity term plus a penalty on the parameter cost**: a term that measures how well the function fits the training data and is continuous in the values of the function at the training inputs, plus a positive multiple of the parameter cost of [[Representation cost (definition)]]. The data-fidelity term may be any continuous function of those values, and the penalty has a positive coefficient. Nothing is assumed about the shape of the data-fidelity term beyond continuity, and nothing about the distribution of the data.

```quote
Suppose that $\AOp:\mathcal{B}\to\mathbb{R}^{M}$ is $w^{*}$-continuous, that $G:\mathbb{R}^{M}\to\mathbb{R}$ is continuous, and that $\lambda>0$. Then
```

## Remarks

- The condition is on the objective only. The model class, the parameter cost and the parameterization are free, which is why a result under this condition names no model system.
- The source's Theorem 3.16 needs more: a data-fidelity term that is lower semicontinuous and coercive, and a representation cost that is coercive modulo a finite-dimensional subspace, for the existence of a minimizer. The condition here is the one under which the infima of the parameter and function problems agree, not the one under which either is attained ([[ongie2026representation]], Section 3.2).
- A data-fidelity term that is an equality constraint is not continuous, and the source treats it separately under stronger structural conditions on the cost (Theorem 3.21).