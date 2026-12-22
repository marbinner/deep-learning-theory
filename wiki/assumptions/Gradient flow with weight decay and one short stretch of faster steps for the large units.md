---
type: assumption
summary: "Gradient flow on the training loss with a weight decay that is later switched off, in which units with a large norm move faster by a factor of the width during one short interval."
axis: algorithm
source: "[[zhou2026learning]]"
locator: "Eq. (3), Section 2, and Section A.2"
review: draft
---

The weight vectors follow

$$\frac{\mathrm{d} w_j}{\mathrm{d}t} = - \lambda_t \, w_j - m \, \gamma_{t,j} \, \nabla_{w_j} \mathcal{L} ,$$

where $\mathcal{L}$ is half the mean squared error on a fixed training sample. The weight decay $\lambda_t$ is a small constant times the number of directions of the target until a certain time, and zero after it. The factor $\gamma_{t,j}$ is one, except in one short interval, in which it is $m$ for the units whose norm is above a threshold.

```quote
Training follows gradient flow with weight decay starting from standard random initialization: [...] The only exception is a short time interval in which $\gamma_{t,i}$ is modified for technical reasons; [...] The change in stepsize is needed only because of a technical challenge that arises when analyzing the symmetrized network dynamics.
```

> [!notation]
> - $\gamma_{t,j}$ — the factor by which unit $j$ moves faster than under gradient flow at time $t$.

## Remarks

- The interval comes after the directions of the target have been found. Its purpose in the proof is to fast-forward a phase in which only the norms of the units adjust (Section D.3).
- The source runs plain gradient descent and sees the same stages (Figure 1).
