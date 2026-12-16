---
type: assumption
summary: The student is trained only by distillation at temperature one, with no weight on the hard-label next-token cross-entropy.
axis: objective
implies: ["[[Knowledge distillation (definition)]]"]
source: "[[busbridge2025distillationlaws]]"
locator: "Section 4.1, Equations (6)-(7)"
review: draft
---

The student's training objective is pure distillation at temperature one: the cross-entropy against the teacher's next-token distribution, with no weight on the hard-label next-token term.

```quote
As our goal is to understand the role of the teacher in the distillation process
we distill in the pure distillation case ($\lambda=1$, Equation 7) to avoid confounding coming from the data, as was done in Stanton et al. (2021).
We verify the choice $\lambda=1$ produces results statistically similar to the optimal $\lambda^{*}$ (see Section G.1).
Similarly, all experiments use distillation temperature ($\tau=1$),
as we found this produces the best performing students
(see Section G.2).
```

## Remarks

- The source writes the weight on the distillation term as `lambda=1` and the distillation temperature as `tau=1`; it checks this choice against the optimal weight (Section G.1) and against other temperatures (Section G.2). The $10^{-4}$ Z-loss used for stability is not part of this condition.
