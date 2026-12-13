---
type: assumption
summary: The training objective is coercive — its value tends to infinity as the parameters grow without bound — the condition that keeps the run of stochastic AdamW in a bounded region of positions.
axis: objective
source: "[[wang2026residence]]"
locator: "Section 3.2, Assumption 4 (i)"
review: draft
---

The training objective is **coercive**: its value tends to infinity as the parameters grow without bound,

$$F(x)\to\infty \quad \text{as} \quad \lVert x \rVert \to \infty .$$

```quote
Growth of the loss. $F(x)\to\infty$ as $\|x\|\to\infty$ (coercivity);

[...]

The small-decay thresholds depend only on the fixed problem data.
```

> [!notation]
> - $F$ — the training objective as a function of the parameters: the population loss whose gradient the sampled gradient estimates on average, as in [[The AdamW state field]].

## Remarks

- The source states this as part (i) of its Assumption 4, the long-time conditions; this note keeps the growth condition alone, and [[The objective is smooth near its critical points and its critical values are isolated]] keeps the other three parts it states locally.
- Coercivity is what keeps the sublevel sets of the objective bounded, and with them the run: it is one of the conditions the source's global results use to reach the neighborhood of an equilibrium from the zero initialization, rather than only conditionally on entry.