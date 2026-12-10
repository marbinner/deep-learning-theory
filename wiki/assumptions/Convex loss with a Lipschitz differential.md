---
type: assumption
summary: The loss of a measure-valued optimization problem is convex and differentiable, and its differential is Lipschitz on bounded sets and bounded on sublevel sets.
axis: objective
source: "[[chizat2018global]]"
locator: "Section 3.2, item (i); Section 3.3, item (i)"
review: draft
---

The loss $R:\mathcal{F}\to\mathbb{R}_+$ of the measure-valued objective $F$ of [[The many-particle limit is a Wasserstein gradient flow]] is convex and differentiable, its differential $\mathrm{d}R$ is Lipschitz on bounded sets, and it is bounded on sublevel sets of $F$. The condition is on the loss as a function of the predictor, not on how the predictor is parameterized: the source uses it to characterize the minimizers of $F$ and to give the flow a unique velocity field.

```quote
(smooth convex loss) The loss $R$ is convex, differentiable with differential $dR$ Lipschitz on bounded sets and bounded on sublevel sets,
```

## Remarks

- The source states the condition twice, once for each of its two structural settings: in Assumptions 3.2 for the 2-homogeneous case and in Assumptions 3.4 for the partially 1-homogeneous case. The two readings are the same condition.
- The bound on sublevel sets is what keeps the flow in a region where its velocity field is defined; it is not a statement about the data or the network.
