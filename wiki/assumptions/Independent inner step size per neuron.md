---
type: assumption
summary: Each hidden neuron has its own inner step size of the repeated-sample update, drawn independently from a symmetric absolutely continuous distribution.
axis: algorithm
source: "[[arnaboldi2024repetita]]"
locator: "Assumption 5"
review: draft
---

In the repeated-sample spherical update of [[Repeated-sample spherical SGD]], each hidden unit $j$ has its own inner step size $\rho_{0,j}$. The values $\rho_{0,j}$ are drawn independently across units from a symmetric distribution that is absolutely continuous with respect to Lebesgue measure.

```quote
For each $j\in[p]$, the parameter $\rho_{0,j}$ is chosen independently from all other neurons, according to a symmetric distribution which is absolutely continuous w.r.t the Lebesgue measure.
```

> [!notation]
> - $\rho_{0,j}$ — the inner step size of the update for hidden unit $j$, drawn independently across units.

## Remarks

- The source writes the number of hidden units as `p`; this note uses the wiki's width $m$ in prose. The inner step size of the single-neuron definition is $\rho = \rho_0/d$ in the theorem that cites this condition.
- The independence is what lets the source apply its single-neuron analysis to each unit; the symmetric density ensures that almost every draw lies in the range the proof needs.
