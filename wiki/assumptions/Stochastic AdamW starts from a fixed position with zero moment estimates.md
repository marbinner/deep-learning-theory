---
type: assumption
summary: A run of stochastic AdamW starts at a deterministic initial position, with both moment estimates and both bias-correction accumulators at zero.
axis: initialization
source: "[[wang2026residence]]"
locator: "Section 2, Algorithm 1, line 1; Section 3.2, Eq. (12)"
review: draft
---

A run of [[AdamW]] starts from a deterministic initial position, with both moment estimates and both bias-correction accumulators at zero:

$$\widetilde m_0 = \widetilde v_0 = 0, \qquad \mathrm{A}_0 = \mathrm{B}_0 = 0 .$$

The bias-corrected averages start from these zero uncorrected estimates, so the first steps of the run carry the bias that the corrections remove as the run goes on; the deterministic limit dynamics starts from the corrected moments of the initial position, the gradient of the objective and the second-moment map of the optimizer at that position.

```quote
The initial moments follow by taking $t\downarrow 0$ in the corrected
continuous averages with zero uncorrected initialization.
```

> [!notation]
> - $\widetilde m$, $\widetilde v$ — the uncorrected moment estimates: the running averages of the sampled gradient and of its entrywise square, before the bias corrections of [[Adam]].
> - $\mathrm{A}$, $\mathrm{B}$ — the bias-correction accumulators: the sums of the step sizes that the corrections divide by. The source writes them `A` and `B`; the wiki's `B` is the batch size, so the second carries an upright letter here.

## Remarks

- The condition is the initialization of the algorithm as the source writes it (Algorithm 1, line 1) and of its deterministic limit (Eq. (12) of Section 3.2); the initial position itself is fixed, and no condition beyond it is placed on the run: the conditional results take entry at a late index as their hypothesis, and the source's escape construction fixes the position too, at the start of the upper well (Example 2, Section 4.3).
- The conditional residence and convergence results of the source are stated conditional on the run having entered a neighborhood of an equilibrium at a late index, and so place no condition on the initialization; the global results reach the equilibrium neighborhood from exactly this zero initialization.
- The escape construction of the source's Example 2 fixes this initialization together with a scalar initial position at the start of the upper well, and decay factors of the two moment estimates that approach one at rates proportional to the step.