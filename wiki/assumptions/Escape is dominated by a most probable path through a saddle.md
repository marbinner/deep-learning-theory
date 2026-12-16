---
type: assumption
summary: "Escapes from a local minimum are dominated by a most probable escape path that passes through a saddle point on the boundary of its basin."
axis: objective
source: "[[mori2022power]]"
locator: "Section 4, Assumption 4.4"
review: draft
---

The escape from a local minimum is dominated by the most probable escape path, which passes through a saddle point on the boundary of the basin of attraction. Along that path the direction of escape is an eigenvector of the Hessian at each point.

```quote
#### Assumption 4.4 (most probable escape path) .

The escape from $\theta^{*}$ is dominated by the most probable escape path (MPEP) [38, 39].
It is known that the direction of the MPEP at one point must be the direction of one eigenvector of the Hessian at that point, and the MPEP passes a saddle point $\theta^{s}$ at the boundary of $\mathcal{A}_{\theta^{*}}$.
```

## Remarks

- The same condition is used by [[xie2021diffusion]], which assumes one most possible path through a saddle between two valleys (Section 3, paragraph "Escape paths").
- It is a condition on the loss landscape and the dominant escape route implied by the weak-noise limit, not a claim that every trajectory follows that path.
