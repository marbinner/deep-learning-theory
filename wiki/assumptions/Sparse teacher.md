---
type: assumption
summary: The teacher is a one-layer network whose weight vector has only a fraction of its components non-zero, so a fraction of the input coordinates is irrelevant to the label.
axis: target
source: "[[saglietti2022analytical]]"
locator: "Section 2"
models: ["[[Teacher-student setup]]"]
review: draft
---

The teacher is a one-layer network whose weight vector has only a fraction $\rho < 1$ of its components non-zero, and the non-zero components are drawn from a standard normal distribution. The labels are the sign of the teacher's output, so the label depends on the relevant coordinates only, and the student has to find which coordinates those are.

```quote
A key feature of this model is that the teacher network is sparse, with only a fraction $\rho<1$ of $\sim\mathcal{N}(0,1)$ non-zero components.
```

> [!notation]
> - $\rho$ — the fraction of the teacher's weight components that are non-zero: the sparsity of the teacher.

## Remarks

- The source writes the fraction as `ρ` and uses $\rho = 0.5$ in most of its analysis.
- The assumption is on the target, because it fixes the function that produces the labels. The distribution of the inputs is a separate condition, [[Difficulty-dependent irrelevant input variance]].
