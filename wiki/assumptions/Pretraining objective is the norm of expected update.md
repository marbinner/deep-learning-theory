---
type: assumption
summary: The pretraining objective whose minimizers are studied is the norm of the expected temporal-difference update of the transformer parameters.
axis: objective
source: "[[wang2025towards]]"
locator: "Section 5, Eq. (10)"
review: draft
---

The pretraining objective is the [[Norm of expected update loss|norm of expected update loss]]: the norm $\lVert \Delta^{\mathrm{TD}}(\theta)\rVert_1$ of the expected temporal-difference update $\Delta^{\mathrm{TD}}(\theta)$ of the transformer parameters, averaged over tasks, transition probabilities and reward functions as in the source's Section 5. The condition fixes the objective.

```quote
This motivates us to consider the Norm of Expected Update (NEU) loss, defined as
$J(\theta)\doteq\norm{\Delta^\td(\theta)}_{1}$.
Similar to Gatmiry et al. (2024),
we enforce a sparsity assumption on the parameter space.
```

> [!notation]
> - $\Delta^{\mathrm{TD}}(\theta)$ — the expected temporal-difference update of the parameters at $\theta$, defined in the source's Eq. (10).
> - $J(\theta)$ — the norm of expected update loss at parameters $\theta$; the source writes it `J(\theta)`.

## Remarks

- The source's Eq. (10) defines the expected update as an average over a query state drawn from the stationary distribution of the transition dynamics, its next state, the distribution over transition probabilities and the distribution over reward functions.
- The sparsity condition on the parameter space is stated separately as [[Sparse looped linear transformer]]; this condition fixes only the objective.
