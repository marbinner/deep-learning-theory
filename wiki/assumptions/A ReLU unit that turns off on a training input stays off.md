---
type: assumption
summary: Once the input to a ReLU unit is zero on a training example, it stays zero there for the rest of training.
axis: trajectory
source: "[[town2026mildly]]"
locator: "Assumption 2, Section 2"
review: draft
---

For every unit $j$ and every training input $x_i$: if $w_j(t)^\top x_i = 0$ at some time $t \ge 0$, then $w_j(t')^\top x_i = 0$ at every later time $t'$.

```quote
For all $i\in[n]$ and all $j\in[m]$, if $w_{j}^{\top}(t)\,x_{i}=0$ for some $t\geq 0$, then $w_{j}^{\top}(t^{\prime})\,x_{i}=0$ for all $t^{\prime}>t$.
```

## Remarks

- Gradient flow through a kink of the ReLU need not have a unique solution. On orthogonal training inputs the condition picks the solution that uses the value zero for the derivative of the ReLU at zero, which is what common software does. The source writes the rest of the paper with that choice.
- On orthogonal inputs a unit whose input on an example is negative does not move along that example, so there the condition adds only the case of an input that is exactly zero.
